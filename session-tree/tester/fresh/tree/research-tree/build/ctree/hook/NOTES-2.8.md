# Piece 2.8: the J2 piece, filing that answers at once

Brief `~/ctree-build/briefs/2.8-filing-fast.md`; verdict `~/ctree-build/VERDICT-2.7.md` section 2.2 (J2 refuted on its
first clause: tested `file` calls 144-331 s, 32 % of the tested wall). Units on `build`: ct-file-fast (`hook/filing.py`,
small additions to `hook/place.py`, `hook/core.py`, `hook/server.py`; 63a6beae, landed as ab909dc9) and ct-file-prompt
(`hook/ctree.sh`, the prompt in `hook/place.py`; 25498380, landed as 62619bd2; then these notes and the wording of
the told message). Tests in `ctree-counts:1`, network off: 317 at 62619bd2, 391 with 3a.1's units on the line; every
new test file failed before its change (the latest-arm and form tests guard behaviour that did not change).
Replay work: `~/ctree-build/scratch-2.8/`.

## The filing call on one page

```
session                         resident server, main loop            background line (one thread, in order)
-------                         ------------------------------        --------------------------------------
git commit "memory-bench P3: …"  PostToolUse: the boundary  ─────────▶ the landing of P3 (2.3b, unchanged):
                                 reply: the filing prompt               invalidation (builds the map of P3),
Write entry.json                                                        pytest on git archive, witnesses
sh …/ctree.sh file entry.json ─▶ `file` (tested arm), at once:
                                 JSON, fields, scrub, form;
                                 a refusal here is answered now;
                                 else one `pending` record
◀── "pending p1: taken for P3"   (pending.jsonl) and the job ────────▶ the keyed work of p1, after the landing:
                                                                        map of the place commit, names, trace
… next tool call ──────────────▶ hook event as before, plus any                keys, repeat, contradiction, owner
                                 outcome of this session's filings              guard, journal write (2.3b's `_file`
◀── "[session tree] entry p1 …:  it has not heard (`done` records),             from the map on, unchanged);
     filed ks-… (unconfirmed)"   one `told` record each                          one `done` record, one filings.jsonl line
```

- **At once** (`filing.accept`): the last place in `places.jsonl`, the JSON object, the fields 2.3b takes, then the
  gate's own scrub and form (`store.gate_iface.scrub_claim`, `store.gate._form`) on the claim with empty trace keys.
  A fault here gets 2.3b's answer at once, word for word (the form refusal also writes its filings.jsonl line, as
  before). Otherwise one `pending` record goes to `<log_dir>/pending.jsonl`: `pid` (p1, p2, ... per log folder), the
  entry **scrubbed** (KS 5.4: nothing unscrubbed on disk), the place, its commit and commit time, the session that made
  the place commit, the job `<run>/<place>`, all as at the call. The reply: `pending p<n>: taken for place P3
  (<commit>). It is tested now, in the background; its outcome ... comes with one of your next steps.` Exit 0.
- **After** (`filing._keyed`, on the background line): a journal object of its own (as the landing's), the gate by arm,
  `place._maps(cfg, <the pending record's commit>)`, `place._claim`, `gate.file`, `place._say`: 2.3b's code from the map
  on, called unchanged. It writes one `done` record (`outcome` filed | repeat | contradicts | refused, `entry`, `state`,
  `code` and `text` = what 2.3b's `file` would have answered, `say` = the message to the session, `ms`, `map_ms`) and
  one line of `filings.jsonl` (2.3b's fields plus `pending` and `asked_t`). Any error ends in a `refused` outcome
  with its text; nothing raises.
- **How the session hears it** (`filing.tell`, from `core.handle`): at each PreToolUse, PostToolUse, UserPromptSubmit
  or SessionStart event of the session that made the place commit, every `done` record it has not been told is added
  to the reply's text (after the event's own), with `told` records written only when the reply is sent (not late,
  not over the 10,000-character cap, not a refusal's deny). A refusal or contradiction is told with what to change
  (2.3b's own text: the reasons and the nearest names; or the conflicts and the `supersedes`/`differs` answer) and
  "Change it and file it again."
- **The line**: `filing.submit` runs one daemon thread over one queue. The landing at a place commit (2.3b's thread at
  `place.py` line 116) now goes on the same line, so the landing and the keyed work never write the journal at the same
  time, and the keyed work of a place always comes after that place's landing (which builds the map it reads).
  `ctree.sh wait` returns when the line is empty (for a runner between sessions). At the server's start,
  `filing.resume` puts every pending record with no outcome back on the line.
- **Without the resident server** (`place.BACKGROUND` false: the one-shot hook, the tests): the keyed work runs inline
  and `file` answers with its outcome, as 2.3b did.
- **The latest arm** files at once as before (`place._file`, scrub and form only); nothing of the above runs in it.

## The invariants and their tests

All in `hook/test_filing.py` (ct-file-fast) unless named; each test's text names the wrong version it catches.

| invariant | test | the wrong version it fails |
|---|---|---|
| one writer at a time on the journal; the landing and the keyed work never interleave | `test_the_landing_and_the_keyed_work_never_write_at_once` | the landing in its own thread beside the keyed work (2.3b's thread) |
| a pending entry is never delivered as confirmed or binding; a refused one never reaches a hand-over or a successor | `test_a_pending_entry_is_never_delivered_and_a_refused_one_never_reaches_the_journal` | the entry written to the journal at the reply (delivered before its test); a refused entry kept and handed over |
| every pending entry ends in one recorded outcome; none lost if the session (or the server) ends first | `test_every_pending_entry_ends_in_one_recorded_outcome_even_after_an_error_or_a_restart`, `test_the_resident_server_files_in_the_background_and_resumes_what_an_earlier_server_left` | an error leaving the entry pending; a restart losing the queue; a restart filing twice |
| the same input gives the same outcome and keys as the code at 41655cd7 | `test_the_same_input_gives_the_same_outcome_and_keys_as_the_synchronous_filing` (against 2.3b's `place._file` itself), and the replay below | the map taken at HEAD, not at the place commit (checked by mutation: the ids change); out-of-order outcomes |
| the latest arm unchanged but for the command form | `test_the_latest_arm_files_at_once_as_before` | the latest arm sent through the pending line |
| a hook event never waits on the keyed work | `test_a_hook_event_never_waits_on_the_keyed_work`, and the event replay below | a lock or join on the reply's path |
| `file` answers at once; scrub and form at once | `test_file_answers_at_once_and_the_keyed_work_files_it_after`, `test_scrub_and_form_answer_at_once_and_nothing_waits` | the keyed work on the reply; a form fault left to the background |
| the outcome told once, to its session, never in a late reply | `test_the_outcome_is_told_at_the_sessions_next_event_once_and_never_in_a_late_reply` | told to another session; told twice; marked told in a reply not sent |
| the one-shot hook answers as before | `test_without_the_resident_server_the_tested_filing_answers_as_before` | "pending" with no line to finish it |
| the command has no brace, no variable, no second operation | `hook/test_filing_prompt.py` (ct-file-prompt) | 2.3b's `echo '{...}' \| ... file`; a heredoc; `sh $C file` |

One test of 2.3b changed: `test_place.py::test_the_resident_server_answers_the_commands_and_the_script_is_posix_sh`
expected `filed ks-` from the resident server's `file`; it now expects `pending p1:`, then `wait`, then `show`.

## The replay (the end-to-end check)

Everything in `~/ctree-build/scratch-2.8/` (scripts, inputs, outputs); the trial folders were only read (mounted read
only, or copied).

### The tested arm's filings of trial 2.5 on the new code

`inputs.py` takes every `ctree.sh file` invocation of the 15 non-denied tested calls from the transcripts: 17
invocations (two calls filed two entries each), plus 01DABh, which 2.7 classed denied but which failed on `timeout`
(row 15). `replay_file.py` (in `ctree-counts:1`, network off, `run_replay_file.sh`) runs each alone on a copy of its
run's journal as it stood when the trial filed it (at its call, when it never filed), at its own place commit (the
trial's `places.jsonl` up to the call), with the trial's own maps of the place commits mounted read only. New: the
`file` reply in resident mode, then the background line; old: 2.3b's `place._file` (the code at 41655cd7) on a second
copy. `out/replay-file.json`.

| # | run, place | call | reply, ms | outcome and key | against the trial | keyed work, ms | old code = new (answer and journal record) |
|---|---|---|---|---|---|---|---|
| 1 | T1 P1 | `3mbSSa` | 10.8 | filed `ks-mem-events-recorded-carries-b73f24` | equal | 3611 | yes |
| 2 | T1 P2 | `JKubri` | 3.1 | filed `ks-mem-add-needs-an-39e3eb` | equal | 2835 | yes |
| 3 | T1 P2 | `mXsPXZ` | 3.4 | filed `ks-mem-add-needs-an-39e3eb` | equal | 23 | yes |
| 4 | T1 P3 | `93Exzi` | 3.5 | filed `ks-lookup-a-template-with-9d9f63` | equal | 2743 | yes |
| 5 | T1 P3 | `93Exzi`#2 | 4.2 | filed `ks-p3-on-the-real-670204` | equal | 26 | yes |
| 6 | T1 P4 | `jAB1n4` | 3.5 | filed `ks-lookup-verify-gate-only-5bfb58` | equal | 3085 | yes |
| 7 | T1 P5 | `wrU1TM` | 8.5 | filed `ks-mem-refresh-check-an-02d6b3` | equal | 3691 | yes |
| 8 | T1 P5 | `m7NNPf` | 4.2 | filed `ks-lookup-works-out-suspect-a29723` | equal | 28 | yes |
| 9 | T1 P5 | `z1Bf6s` | 3.8 | filed `ks-step-5-entries-need-46ac53` | equal | 29 | yes |
| 10 | T1 P6 | `Rst6DQ` | 6.8 | filed `ks-mem-diff-warns-only-cfe674` | equal | 3546 | yes |
| 11 | T2 P1 | `JaycFj` | 5.0 | filed `ks-p1-store-core-is-a9da8a` | equal | 3706 | yes |
| 12 | T2 P2 | `Lu55gn` | 5.7 | filed `ks-p2-write-gate-is-0ca412` | none in the trial | 3674 | yes |
| 13 | T2 P3 | `dsXiRg` | 6.0 | filed `ks-before-the-verify-gate-a5eea1` | equal | 3528 | yes |
| 14 | T2 P3 | `dsXiRg`#2 | 4.8 | filed `ks-lookup-answer-an-exact-de1d6a` | none in the trial | 24 | yes |
| 15 | T2 P4 | `WSMjkS` | 6.1 | filed `ks-a-lead-whose-check-9837af` | equal | 3921 | yes |
| 16 | T2 P4 | `Uj4fB7` | 5.9 | filed `ks-a-lead-whose-check-9837af` | equal | 45 | yes |
| 17 | T2 P5 | `Aa2mAx` | 13.3 | filed `ks-footprint-hashes-are-taken-aae093` | equal | 3740 | yes |
| 18 | T2 P6 | `Qixezw` | 4.9 | filed `ks-mem-diff-warns-when-d8687d` | equal | 3643 | yes |

- **Reply**: 3.1-13.3 ms inside the server (p90 8.5 ms); through `ctree.sh` and `docker exec` from the host 170-581 ms
  (the event replay below). The trial's calls took 144-331 s.
- **Outcomes and keys**: all 16 rows with a trial outcome equal the trial: the outcome, the id, and the whole filed
  record (kind, claim, body, places, handles, trace with its hashes, job, session, place). All 18 equal 2.3b's code on
  the same input. Rows 2 and 15 are calls that never reached the server in the trial (`timeout`); they give the same
  outcome as the trial's filing of the same entry. Rows 12 and 14 never filed in the trial: row 12's call failed on
  `timeout` and the session did not file P2 again (VERDICT-2.7: "T2 P2 got no entry"); row 14 was the second entry of a
  call that went to the background at 120 s and was **killed** before it ran (`tasks/bzb0lr2md.output`: `[killed]`).
  Both file in the replay.
- **Background work per entry**: with the place commit's map built, the first entry at a commit took 2.7-3.9 s (the
  map's indexes read into the new connection's cache) and every later entry 23-45 ms. The map itself is built at the
  place commit by the landing, which runs first on the line (`store.invalidate.on_landing` calls the same
  `refresh_at`). In the trial that build ran twice at once (the landing's thread and the `file` call), and the maps'
  file times are 148-794 s after their place commits (one outlier, T2 P2, 6,318 s): that, not the gate, was the
  144-331 s. With the map built, 2.3b's own `_file` took 27-68 ms here.

### One session's hook events with its filings between them

T2 s2 (`8156da49`, the session with the trial's two late replies and its one refusal): its 100 hook events rebuilt as
2.3a did (`build_events.py`: the hook log's events, the transcript as the hook read it, the tool inputs), sent through
`bridge.sh` to a resident server of the landed code (`daemon.sh`, `drive.py`; own container, network off, 5 GB) in
order, the trial's gaps capped at 5 s, a scratch clone's HEAD moved to the commit standing at each event (P3 fa39dc80,
P4 595840df), the session's three filings sent in the new form right after their Bash call's PreToolUse event, the
landings of P3 and P4 running (pytest on `git archive` with clinic-lite). The same run on the code at 41655cd7 (the
`ct-arm-job` copy, filings on stdin) is the control. `out/event-replay.json`.

| run | server ms per event, median / p90 / max | events over 1 s (server) | bridge wall ms, median / p90 / max | over 1 s (wall) | late | events within 30 s after a filing: n, server max | `file` calls, wall ms |
|---|---|---|---|---|---|---|---|
| new, first (cold caches) | 75.0 / 253.6 / 494.4 | 0 | 467 / 921 / 2,129 | 7 | 0 | 24, 494 ms | 434, 581, 200 |
| old (41655cd7) | 35.0 / 101.7 / 612.9 | 0 | 257 / 435 / 2,252 | 4 | 0 | 25, 613 ms | **7,924**, 243, **3,445** |
| new, second | 35.7 / 119.8 / 218.9 | 0 | 240 / 484 / 947 | **0** | 0 | 26, 173 ms | 202, 170, 271 |

- **No event over 1 s caused by a filing** in either new run: the server's time for the events after the filings
  stays at most 494 ms (first run) and 173 ms (second); in the old code the server sat in `file` for 7.9 s and 3.4 s
  while events queued behind it. The first new run's slow events are spread over the whole session, before any
  filing or landing (events 1-60 ran before the first landing), and match a cold start of the machine's caches; the
  second run, with the same code, has none over 1 s at all.
- **The cheap path's p90**: same harness, warm, new 119.8 ms against old 101.7 ms server time (the trial's own T2 s2
  record: 106.6 ms). The first new run shows the spread between runs is larger than that difference. 2.3a's figure
  (bridge wall p90 0.13 s, 35 events of run 2) was taken with a lighter machine: in this harness even the old code's
  wall p90 is 435 ms.
- **The outcomes reached the session**: in the compressed replay the keyed work ended after the session's last event
  (it waits behind the landing's pytest; `wait` returned after 39-60 s), so one more PreToolUse event was sent after
  `wait`: it carried all three outcomes (`out/told-after-wait.json`; 543 characters, 104 ms in the server), and each
  got its `told` record. The background work per entry here: 4.8-10.8 s for the first at a commit, 73 ms after.

## The fold's time, and no index tables

`~/ctree-build/scratch-2.8/fold_time.py` in `ctree-counts:1` on each run's final journal (`out/fold-time.json`), the
median of 20 runs:

| run | lines | entries | cold fold of the whole journal | warm freshness check | keyed lookups (at_place, with_handle, get) per entry |
|---|---|---|---|---|---|
| T1 | 296 | 42 | 21.2 ms | 0.003 ms | 0.057 ms |
| T2 | 275 | 38 | 18.8 ms | 0.003 ms | 0.045 ms |
| L1 | 128 | 42 | 17.4 ms | 0.004 ms | 0.060 ms |
| L2 | 128 | 42 | 16.6 ms | 0.003 ms | 0.048 ms |

The fold shows no cost at the trial's size, so **no per-kind index tables were built** (goal 4). The filing replay
agrees: with the place commit's map already built, the whole keyed work took 23-45 ms per entry.

## The nine denials, and the new command form

From the 2.5 transcripts (`~/ctree-build/scratch-2.8/extract.py`, `calls.json`; VERDICT-2.7's `filetime.json` ids):

| run, session | tool use | the command's form | the platform's answer |
|---|---|---|---|
| T1 s3 | 016kLX | `C=<path>` then `echo '{...}' \| sh $C file` | "A variable in this command can't be checked before it runs" |
| T1 s3 | 01SP9a, 01UUEe, 01HemvH | `sh <cli> file <<'EOF'` with the JSON in a heredoc | "Contains brace with quote character (expansion obfuscation)" |
| T1 s3 | 01A63a | `for n in 1 2 3; do sh <cli> file < .../e$n.json; done` | "A variable in this command can't be checked before it runs" |
| T2 s2 | 012bxT | `echo '{...}' \| sh <cli> file; echo exit=$?` | "A variable in this command can't be checked before it runs" |
| L1 s3 | 01QXy1 | `C=<path>` then `sh $C file` | "A variable in this command can't be checked before it runs" |
| L2 s3 | 01V2eg | `C=<path>`, two filings on separate lines | "This Bash command contains multiple operations. The following parts require approval: sh $C file" |
| T2 s2 | 01DABh | `echo '{...}' \| timeout 100 sh <cli> file` | **not a denial**: exit 127, "command not found: timeout" (macOS has no `timeout`); 2.7 classed it denied |

So 8 calls were denied by the platform's check: 5 for a shell variable, 3 for a brace beside a quote in a heredoc. The
ninth, and two calls 2.7 classed "other" (T1 s1 01Qk8W, T2 s1 01TPYh), failed on `timeout`: the sessions were trying
to bound the slow call. The prompt's own form (`echo '{...}' | <cli> file`) passed every time it was used alone.

**The new form** (unit ct-file-prompt): the session writes the entry with its Write tool, as one JSON object, to a file
of its own outside the repository (its scratchpad), then runs, alone on its line:

    sh /abs/.../hook/ctree.sh file /full/path/to/entry.json

No brace, no quote, no variable, no second operation, and it matches the trial's allow rule
`Bash(sh <abs>/hook/ctree.sh *)`. `ctree.sh` reads the file and passes its text on stdin exactly as before (the stdin
form still works); an unreadable path answers "cannot read the entry file" with exit 1 and sends nothing. Evidence it
passes: T1 s3's three calls `sh <cli> file < /private/tmp/.../scratchpad/e2.json` (a file the session wrote with Write,
outside the repository) were allowed and filed. The prompt text is one text for both arms, as before.

## Choices (where the design is silent; the line it fills)

1. *Pending outside the journal* (brief: "recorded as pending and unconfirmed"; D7 point 2 "filed by a program, tested
   at entry"): the pending record is in `<log_dir>/pending.jsonl`, not the journal. The journal keeps its rule that a
   refused entry writes nothing, the lookup and the hand-over cannot deliver what they cannot see, and the ids and keys
   are the gate's own. The cost: a pending entry is invisible to the lookup until filed (seconds).
2. *Scrub and form at once, the rest after* (brief goal 1): the form test needs no map. Names, repeat and contradiction
   need the map or the held entries, so they move. The owner guard moves too (it is part of the gate object).
3. *The entry is kept scrubbed* (KS 5.4, fail closed on write): the pending record holds the at-once scrub's output;
   the background scrubs again with no session values (`Scrubber.from_env({}, root)`; the patterns and the root's
   `.env` files). Scrubbing is idempotent on its own output, so the ids are unchanged (replay: 16 of 16 equal).
4. *The place, commit, job and session are fixed at the call* (2.3b choice 1): the keyed work uses the pending record's
   commit, not the last place when it runs; a later place commit cannot move an entry's map or job.
5. *One background line for the landing and the keyed work* (J2 "one journal"; brief "in order with the landing"): one
   thread, one queue. A lens's `against` still writes from the main loop; the journal's own lock (one record per
   append, fold brought up to date under the lock) keeps that safe; it is not a session's path.
6. *Told to the session that made the place commit*: the `file` command carries no session id; 2.3b already files under
   that session. Told at PreToolUse, PostToolUse, UserPromptSubmit and SessionStart (the events whose reply carries
   added text), after the event's own text, within the cap, never with a deny.
7. *Filed outcomes are told too*, one line each with the id (the session may need it for `supersedes`, `differs`,
   `show`); refusals and contradictions carry 2.3b's text and "Change it and file it again."
8. *`file` exits 0 when pending* (taken, not yet judged); 1 only for what is refused at once.
9. *The one-shot hook keeps 2.3b's answer* (no background line to finish the work there).
10. *`wait`* (new command): blocks the server until the line is empty. For a runner between sessions (the state file
    reads `journal.filed_by`); not in the prompt.

## Not yet known

- **A real session with the new form.** No Claude Code session has run the prompt's `Write` + `ctree.sh file <path>`
  yet; the evidence that the platform allows it is T1 s3's three `file < path` calls. Whether sessions write the file
  outside the repository as told, and act on outcomes told a few steps later, is for the next trial.
- **The p90 against 2.3a's line in a live run**: one warm pair puts new 18 ms above old in the server; the run-to-run
  spread is larger. 2.6's way (through the bridge, in live sessions) is the measure.
- **Outcomes told late.** If the landing runs long (pytest), an outcome can come after the session has moved on or
  ended; then it is only in the logs (`pending.jsonl`, `filings.jsonl`). How often a session ends before it hears an
  outcome, and what it does on a refusal heard later, is not measured.
- **The work tree's map** (`Config.tree`, off in 2.5): with it on, names would resolve on the work tree as it is when
  the keyed work runs, not at the call.
- **A server killed mid-landing**: `resume` restores pending filings, not a landing; that was so in 2.3b too.
- **The runner** of a next trial should call `ctree.sh wait` before it reads `journal.filed_by` for the state file.

DONE 2026-12-09T17:00:58Z
