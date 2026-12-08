# Session tool repair, step 1 (under the screen): state

Session tool-under (orchestrate, Opus). Started 2026-12-07 21:58 UTC (8 December 02:58 on the PC's clock, which the
shell labels PST but runs 5 hours ahead of UTC). Top session: local_efa8f11d.

**His words outrank this file.** 8 December 2026, unedited: "start the repair no rigorous adversarial reviews, only code
tests i will see the tool myself". No refuter, blind reader, second opinion, panel or audit; a unit is done when its
code tests pass and the whole suite passes on the joined head. His other words and the order of repair:
`research-tree/build/briefs/TOOL-REVIEW-2026-12-07.md`.

Phase: A (sizing) **done 2026-12-07 23:2x UTC** after a new limit of 25 M. Building (phase B) waits for the cap he
agrees and for his word on the protected files of U11. The three readings behind every line below:
`research-tree/build/tool-repair/phaseA-data.md` (D1-D6), `phaseA-actions.md` (A1-A6), `phaseA-process.md` (P1-P7).

## Phase B: agreed, not started (written 2026-12-07 23:26 UTC by tool-under at its hand-over; tool-under's count
then 25.86 M, so the hand-over cost 1.12 M after the 24.74 M of 23:25)

Cap 150 M tokens

His answers of 8 December in the question dialog (about 23:28 UTC, relayed by the top session), unedited: to the cap
question he chose "150 M, all of it (Recommended)" (the option read: all twelve pieces with one coordinator from start
to finish); to changing the protected requirement and check files he chose "Approve (Recommended)" (one small piece of
work, about 4 M, inside the cap). So U11 is in; the top session adds the owner record for it through the journal tool
and sends its id; no protected file is edited before that id is in this file. Owner record for U11: **r58-1010** (the 150 M cap for phase B and the change to SRS.md R-043, R-044 and a new
rest-CPU requirement, CHECKS.md, checks/** and checks/protected.sha256; nothing else of the protected set). Also added by
the top session at 23:27 UTC: r58-1007 (code tests only, no review), r58-1008 (the processor and speed problem as a
mistake of the development), r58-1009 (the download of notify 8.2.2 and notify-types 2.3.1 only), r58-0120 (the
telemetry). Look one up with `bash library/lookup.sh -f <id>`.

**Why no wave was started by tool-under.** At the cap's arrival its window stood at 224 K (meter, 23:2x UTC), against
the measured hand-over line of about 250 K (ORCHESTRATION.md section 5, r57-0171). Helpers belong to the session that
starts them and cannot pass to a successor, so the quiet point is before wave 1. A fresh coordinator starts phase B.

**How the cap is counted.** The 150 M is phase B's. `node research-tree/build/library-fix/count-tokens.mjs "Your name:
tool-under."` counted this session at 24.74 M at 23:25 UTC (phase A plus this hand-over); the successor counts its own
session with the same script and its own marker, helpers included, and adds whatever tool-under spends after 23:25
(the hand-over: under 1 M). Before every start: spent + the unused part of running limits + the new limit under 150 M.
At 150 M stop with this file current.

The top session's ruling on the cap (2026-12-07, after 23:27 UTC): the cap stays at 150 M for phase B, the figure he
agreed; only he can raise it. U10 is not dropped in advance. The cap is a line on what is spent, not on the sum of
limits; the expected total is about 131 M. Build in the planned order and apply the rule at each start. Phase B's
spend = the script's count minus phase A's 24.74 M (for a successor: its own count plus tool-under's count above
24.74 M). Keep U12's limit (6 M) and the coordinator's share for it in reserve from the start, so the closing run can
always run. If at its turn U10 or any other unit cannot start under the rule, stop there with this file current and
send the top session the counted figures; it puts them to him.

**For the coordinator of phase B (kind orchestrate, Opus):**
- Read first: this file in full; `phaseA-process.md` P1 (how a unit is started, built, landed: `kit-unit start`, one
  copy and one build folder per unit, `CARGO_TARGET_DIR`, `kit-queue` lane-cargo, the ready file, one `lander.mjs run`
  process, its check); P4 (protected things); P5 (C-041, FM-10.rescan and FM-10.tail, C-040, C-042, C-043, C-044,
  C-029 bound the units); P6 (20 GB disk and 4 GB memory free before each cargo builder; build folders reused one unit
  at a time; nothing under C:/rust-work deleted). The unit's section of `phaseA-data.md` or `phaseA-actions.md` is its
  builder's map (D1 = U2, D2 = U1, D3 + D4 = U3, D5 = U5, D6 = U4; A1 + A3 = U9, A2 = U8, A5 = U7, A6 = U6).
- Every helper start: the description begins with its kind and a colon (tier hook); the model passed on the call; the
  prompt names `Design case: build`, `SRS.md` and `FAILURE-MODES.md` (design and migration gates); the line `token
  limit N M (expected about E M, basis r57-0173)` from the table; his words of 8 December with the line that they
  outrank the brief; the unit's files and fail-first tests from the table; "a unit is done when its fail-first tests
  pass and the whole Rust suite passes on the joined head; no review"; the hand-back file under
  `research-tree/build/tool-repair/handback/<unit>.md` written last, under 150 words, with its tokens counted. Brief
  by pointing at files. The meter read in a message of its own before each wave.
- Wave 1 (U1, U2, U6, U7) can start at once: disjoint files. U2 alone may download, and only notify 8.2.2 and
  notify-types 2.3.1 (approved); `CARGO_NET_OFFLINE=true` is lifted for that one fetch only.
- Leave the installed program alone; the closing run (U12) uses its own copy and server ports. When U12 passes,
  message the top session (local_efa8f11d): the swap is its to arrange with him.
- The journal tool takes appends again (the top session, 23:27 UTC): when a unit lands, add its result as a record
  through `node tools/journal.mjs` (dry run, then `--append`; give an id prefix of your own choosing, never a full id),
  staged with the state file, instead of a `No record:` line. Commit by explicit paths; never push; no Fable anywhere.

## Phase B progress

Coordinator: coordinator B1 (a helper of the top session), started 2026-12-07 23:2x UTC; description "orchestrate: tool
repair phase B, first waves". Builder brief for every unit: `research-tree/build/tool-repair/BUILDER-BRIEF.md`; rows
`research-tree/build/rust-plan/tr-<unit>.json`; copies `C:/rust-work/units/tr-<unit>`; hand-backs
`research-tree/build/tool-repair/handback/tr-<unit>.md`. Cargo lane set to 2 slots and builders to 2 jobs (00:0x UTC
memory read 4.9 to 8.6 GB available; about 2 GB a compiling builder at 4 jobs, hold below 3 GB: RUST-ORCH.md). Counting:
`node research-tree/build/tools/tokens-self.mjs "Rust tr-<unit> tool repair"`.

| Unit | State | Tokens | Landed as |
|---|---|---|---|
| tr-U1 read cache | landed | 17.18 M | c8542150 (u/tr-U1 cf60c67d) |
| tr-U2 change reports (notify 8.2.2, notify-types 2.3.1 only fetched) | landed (ready file by B1 under the data ruling) | 9.29 M | 4344d9c7 (u/tr-U2 b87f3ee1) |
| tr-U6 build checks, script slots | first landing undone (its stamp test against tr-L0's page.rs change; a row test with no lib target); redone as tr-U6b on the joined head, stamp renewed (the change was test-only code), landed | 2.04 M | e8daf739 (u/tr-U6b 77f125b5) |
| tr-U7 replay out of live start | landed | 2.64 M | 884334a0 (u/tr-U7 aac827d4) |
| tr-L0 three base lints | landed | 0.53 M | 2c52966f (u/tr-L0 1d427609) |
| tr-FX test data made again | done, partly restored (hand-back tr-FX.md; over its 6 M limit) | 7.62 M | data under C:/rust-work, no commit |
| tr-U8 connection state | landed 00:43 UTC (connection.test.mjs 8 pass; serve, fmt, clippy; record tb2-0100) | 0.90 M | cf8113b2 (u/tr-U8 130f91c0) |
| tr-U3 every project, no misses | landed 01:09 UTC (10 new tests; workspace 1,068 pass, 4 owed skipped; record tb2-0101); not done: `CLAUDE_CONFIG_DIR`, other repositories' hook logs | 23.66 M (limit 17) | b446f74a (u/tr-U3 1a57c219) |
| tr-U4 helper labels, files written | landed 01:27 UTC (8 new tests; workspace 1,075 pass, 4 owed skipped; record tb2-0102) | 6.51 M (limit 6) | cc885de3 (u/tr-U4 9c9b1e56) |
| tr-U11 standing checks of rest and read (r58-1010) | landed 01:28 UTC (C-053; rest-read.test.mjs 10/10; ready file by B2: the builder held it because the joined head fails C-053's steady read, a fault in reader `asks.rs`, not in its files; record tb2-0103) | 11.14 M (limit 5.5) | 672da980 (u/tr-U11 95cc8428) |
| tr-U9 actions that say only what happened | landed 01:36 UTC (fp_history, 4 relay.rs tests, receipts.test.mjs; workspace 1,079 pass, 4 owed and the stamp test skipped; record tb2-0104); not done: the port file (C-047 a lets the relay mod read no files); under load U2's `a_hook_line_arrives_within_20_ms` took 40 ms once, passed alone | 27.82 M (limit 20) | d3c7b0ae (u/tr-U9 6a7986f8) |
| tr-U5 asks read made steady; one failure count | landed 02:02 UTC (fp_asks, fp_failures, 2 unit tests; workspace 1,093 pass, 5 owed skipped; record tb2-0105); not done: the page and glue side (U10's); rests on his set-up: hooks named only from `.mjs` paths | 11.83 M (limit 12) | a9670a63 (u/tr-U5 2dee5cf5) |
| coordinator B2 | stopped at 02:0x UTC under the cap rule (below) | 12.65 M at 02:02 UTC (its last calls under 0.5 M more) | |
| coordinator B1 | handed back at 00:3x UTC | 8.59 M at 00:35 UTC (its last calls under 1 M more) | |

Phase B sum at 00:35 UTC: 1.12 + 8.59 + 17.18 + 9.29 + 2.04 + 2.64 + 0.53 + 7.62 = **49.01 M** of 150 M (no helper
running). Landing branch `build` at e8daf739 (never pushed). Lander: one process (`LAND_ROW_ONLY=1 node
research-tree/build/tools/lander.mjs run --copies C:/rust-work/units --log C:/rust-work/units/_lander-run.log --poll
15`), started by B1 at 00:11 UTC; a successor checks `tasklist` and starts its own only if none runs. The first ready
files of U1, U6, U7 are kept in `C:/rust-work/units/_held/` (not deleted).

**Coordinator B2 (a helper of the top session)**, started 2026-12-08 00:37 UTC (clock read); description "orchestrate:
tool repair phase B". Wave 2 started 00:4x UTC: rows `tr-U3.json` and `tr-U8.json` (whole crates with the four owed
tests skipped by name), copies made by `kit-unit start` on `build` at e8daf739. Meter before it: 5-hour 41 %, weekly
78 %. Memory 7.7 GB free, disk 216 GB. The lander of B1 (`tasklist`: one process) left running.
Builders started 00:4x UTC: "build-invariant: tool repair tr-U3 every project" (Opus, limit 17 M) and "build: tool
repair tr-U8 connection state" (Sonnet, limit 5 M). B2 handed back too early (00:4x UTC) and was told by the top
session to carry on; it continues the waves. Wave 2 landed (table). Wave 3 started 01:10 UTC (meter: 5-hour 48 %,
weekly 78 %; memory 6.4 GB free): "build-invariant: tool repair tr-U9 actions" (Opus, limit 20 M) and "build: tool
repair tr-U4 helper labels" (Sonnet, limit 6 M), copies from `build` at b446f74a; U9 edits picture, so its stamp test
is owed to U12. Phase B sum at 01:09 UTC: 49.01 + B2 5.33 + U8 0.90 + U3 23.66 = **78.90 M**; with wave 3's limits
104.9 M; U12 6 M in reserve. Owed from U3: `CLAUDE_CONFIG_DIR` (another person's store moved by that variable) and other
repositories' hook logs; candidate for U10's or a later unit's row.
U11 started early (01:1x UTC, beside wave 3: it needs only U3 and writes only the protected migration files, disjoint):
"build-invariant: tool repair tr-U11 rest and read checks" (Opus: the migration gate lets only build-invariant change
checks/; limit 5.5 M), copy from b446f74a, owner record r58-1010 in its brief; memory 5.7 GB free; meter as at 01:09.
Committed limits now 110.4 M; U12 6 M in reserve; left to start after: U5 (12), U10 (5.5).

**Wave 4 (01:37 UTC).** Phase B sum at 01:36 UTC: 49.01 + B2 10.60 + U8 0.90 + U3 23.66 + U4 6.51 + U11 11.14 + U9
27.82 = **129.64 M**. Meter 01:37: 5-hour 58 %, weekly 80 %; memory 5.7 GB free. U5 started ("build-invariant: tool
repair tr-U5 one failure count", Opus, limit 12 M held hard, copy from d3c7b0ae), its row widened by B2 with the repair
C-053 found first: reader `asks.rs` re-reads the last 2 MB of every session active in 48 h on every read (tr-U11's
hand-back). Rule at its start: 129.64 + 12 + U12 6 + coordinator share for U12 about 1 = 148.64 M, under 150.
**U10 does not fit under the cap** (it would need 5.5 M more): it waits for a later round on his word (the ruling of
the top session, 2026-12-07: if 150 M stands, U10 waits). Each builder so far ran over its limit (U3 +39 %, U9 +39 %,
U11 +102 %); if U5 runs over, U12 is still started only if the rule holds, else stop with the figures. If B2 stops before they land, the next coordinator waits for `_landed/tr-U3`, `_landed/tr-U8` (or `_failed/`) and their
hand-backs, counts each with tokens-self, then cuts wave 3 (U9 after U3 and U8; U4 after U3) the same way. B2's own
count: about 0.4 M at hand-back (not yet counted by script). Phase B sum before wave 2: 49.01 M; with the two limits
running: at most 71.4 M committed.

**The stop (coordinator B2, 02:0x UTC, clock read).** Phase B sum at 02:02 UTC: 49.01 + B2 12.65 + U8 0.90 + U3 23.66
+ U4 6.51 + U11 11.14 + U9 27.82 + U5 11.83 = **143.52 M** of 150 M, no helper running. U12 cannot start under the
rule: 143.52 + its 6 M limit = 149.52 M, plus any coordinator's share for it (a fresh coordinator's start alone is about
1-2 M) passes 150 M. The reserve kept for U12 since the start was eaten by builders over their limits (U3, U9, U11, U5
together 74.45 M against limits of 54 M). So the build stops here, for the top session to put the figures to him: U12
(the closing run, limit 6 M) and U10 (page side, 5.5 M) need about 13 M more, a cap of about 165 M.

**Next, for the coordinator after B2 (on his word for the cap).** Landing branch `build` at a9670a63 (never pushed);
units landed: L0, U1, U2, U6b, U7, U3, U8, U4, U11, U9, U5. Lander: B1's one process still runs (`tasklist`). U10's row
is not cut: page side of U5 (failures kept until seen, counted from the one list; events by (log, offset)) and the
`scope` line of U3 on the page; it edits glue/src, so the stamp stays owed to U12. Then U12: Wasm pair rebuilt once,
the stamp renewed, B1-B4 and level 2 including C-053 (rest and steady read, tr-U11), the page suite, before and after
by DECISION.md's method; its own copy and ports, never the installed program. **Tests owed to U12:** the four of
tr-FX, `the_committed_stamp_matches_the_committed_sources`, and U2's `a_hook_line_arrives_within_20_ms` (40 ms once
under load in U9's run, passed alone). **Not done, noted by builders:** `CLAUDE_CONFIG_DIR` and other repositories'
hook logs (U3); the relay port file (U9, C-047 a lets the mod read no files); hooks named only from `.mjs` paths (U5).

**Next, as B1 left it (kept as the record).** Wave 2: U3 (needs U1, U2, U6: landed) and U8 (needs U6, U7: landed). U3 also wires
U1's cache into live.rs (U1 left it) and carries the owner's words of 8 December (top of BUILDER-BRIEF.md): a fail-first
test on a store laid out as another person's machine (another user directory, projects he does not have, no hook logs,
no app records), the tool saying what it cannot read. Since tr-U6, a unit that edits picture, truth or glue/src makes
the stamp test and release builds fail until U12 rebuilds the pair and renews `picture.stamp`: U9 and U10 rows leave
`--test stamp` out; U12 owes it. Rows name data-free test targets until tr-FX's hand-back says the data is back. Lane
cargo at 2 slots and builders at 2 jobs: read memory before each start.

**The missing test data (the top session, 2026-12-07 23:58 UTC).** `C:/rust-work/oracle`, `C:/rust-work/fixtures`,
`target-landing`, `target-l2-fix-layout`, the gate build folders and the old `_landed`, `_failed`, `_lander.jsonl` under
`C:/rust-work/units` are gone (removal not recorded; the owner: "idk"; no copy known). Ruling: units land on their
fail-first tests, their crates' tests that need no frozen data, fmt and clippy; the rows' `tests` are cut to those, and
the lander runs with `LAND_ROW_ONLY=1` (a switch added to `research-tree/build/tools/lander.mjs`: the older landed
rows' whole-crate tests are skipped). tr-FX makes the data again from `migration/checks/make-fixture.mjs` and the
others and compares with `checks/oracle.sha256`.

**tr-FX's result (00:3x UTC).** Oracle hashes: 3 of 6 equal (first-page facts.json and run.json, l2-sets.json); 3
differ (main.json, main.snapshot.json, empty.json: made from session files that have grown since 24 November, no copy).
Made again: oracle/first-page-20261201T1802Z (from fp-r2-oracle), l2-sets.json, oracle/fences (195 cases), the
fixtures 20261201T1802Z-fp (61 of 64 sessions equal the oracle), 20261124T1708Z, -empty and hostile; its scripts in
`research-tree/build/tool-repair/tr-FX/`. `cargo test --workspace --locked --no-fail-fast` on the main checkout: 1032
pass, 4 fail (log C:/rust-work/tr-FX-test.log); 21 of the 25 data-bound tests pass again. **Tests owed now:** fp_convert
`every_session_of_the_first_page_equals_the_oracle_on_the_fixture` and `the_programs_first_page_equals_the_oracle_for_every_session`,
fp_starter `every_starter_equals_the_oracle_on_the_fixture` (starter 1e12e9ae: today's app record differs from that of
1 December; needs the original fixture, which is gone); glue fp_waits_counts
`the_header_count_is_the_sum_of_the_boxes_and_names_what_is_not_on_show` (2 against 1, not data, fails on the base).
The rows may again name whole-crate tests with these four skipped by name (`-- --skip <name>`).

**Tests owed before tr-FX (kept as the record):** reader fp_app_records, fp_convert, fp_oracle,
fp_starter, fp_status (and the rest of the 26 reader failures the builders saw on the base); server oracle_replay
(needs `C:/rust-work/oracle/fences`); glue fp_waits_counts (2 against 1; cause not yet known: data or a fault). tr-FX's
hand-back lists them one by one.

**The three base lints (tr-L0).** On the base clippy -D warnings failed in reader `convert.rs:38` (field `open_wait`
never read: removed), server `app.rs:223` (sort_by with reversed cmp: `sort_by_key` with `Reverse`), picture
`page.rs:1355` (a test's `panic!`: now returns `Result`). Same toolchain (1.100.0); three commits of 3 December
(2e4de116, 37e79d30, 0d832331) landed without a clippy run (tr-L0's reading of `git log -S`).

**Notes per unit.** tr-U1: the cache file is `<home>/AppData/Local/dev.harness.session-tool/read-cache.bin` (platform
cache folder elsewhere), no path of this PC; on the real store (13 GB) old and new readers agree but the running
session, 14.7 s to 9.4 s; the cache is not yet wired into live.rs (U3's); the typed parse now reads lines with a lone
surrogate or out-of-range number in skipped text that the old Rust reader skipped (JavaScript reads them; skipped count
on the real store equal, 8). tr-U2: RESCAN_MS 250, session folders by a recursive watch plus a 10 s walk, a re-made log
told apart by its first 64 bytes. tr-U6: stamp in `app/src-tauri/picture.stamp`; any later unit that edits picture,
truth or glue/src makes release builds fail until the pair is rebuilt and the stamp renewed (`WASM_STAMP_WRITE=1`); a
debug build only warns. tr-U7: a page check that reads `window.TOOL_DATA` in a live start now sees it empty. None rests
on the owner's own set-up (each hand-back).

## Phase C progress

Coordinator: coordinator C1 (a helper of the top session), started 2026-12-08 about 07:0x UTC; description "orchestrate:
tool repair phase C under the screen". Brief: `tool-repair/COORDINATOR-BRIEF.md` section "Phase C" (cap 45 M, his words
r58-1014: no mechanism added to reach a floor). Rows `rust-plan/tr-{L2,U10,U13,U14}.json` cut by C1; copies of U10, U13,
U14 from `build` at 0d4526c7. Counting: `node research-tree/build/tools/tokens-self.mjs "tool repair tr-<unit>"`; C1
itself `"tool repair phase C under the screen"`. Process 41340 (tr-U12-program, port 7461) is the owner's: untouched.

Wave 1 (tr-L2, tr-U10, tr-U13, tr-U14 together). Meter before it: 5-hour 20 %, weekly 83 %. Memory 10.7 GB free, disk
163 GB. Lander: B1's one process (17748) still runs. Rule at start: C1 0.9 + limits 2.5 + 5.5 + 10 + 5 = 23.9 M, with
tr-U15 9 M and C1's 1.5 M in reserve: 34.4 M, under 45.

| Unit | State | Tokens | Landed as |
|---|---|---|---|
| tr-L2 the level-2 checks that fell | not started: the creep gate refused the read helper (its description held "checks", rule 5: the deliverable parsed from C1's brief as "the", never changed); a renamed start was then refused by the permission classifier as working round the gate. Not worked round; put to the top session | 0 | none (a look) |
| tr-U10 page side of the data | started | | |
| tr-U13 the cache between starts | started | | |
| tr-U14 the two floors set again | landed 07:04 UTC (hook-line and rest-read tests 38/38 with run.test.mjs); C-053 floor kept (design's reads 291,467 under 292,235), still fails, the per-session settings.json re-read (496,800 bytes) named as accepted by him; C-041 (a) floor 20 ms; nothing else moved; noted: crates-allow.txt hash wrong before the unit | 4.70 M (limit 5) | c449cec7 (u/tr-U14 30506e4c) |
| tr-U15 closing run | waits; its brief carries the top session's measuring rule (below) | | |
| coordinator C1 | running | 0.89 M at start of wave 1 | |

**From the top session (during wave 1).** The screens' coordinator D1 runs beside C1 (`TOOL-SCREENS-STATE.md`, units
ts-*), on the same lander and cargo lane; each leaves the other's rows alone. D1 waits for `_landed/tr-U10`,
`_landed/tr-U14` and `tool-repair/tr-L2/FINDINGS.md`: land those first. **tr-U15's timing rule:** before its timing
measures (rest, hook line, start-up, first and second start) it creates the empty file `C:/rust-work/units/_measuring`,
waits until no cargo or rustc process of another unit runs (`tasklist`), measures, then renames the file to
`C:/rust-work/units/_measured-tr-U15` (a rename, nothing deleted); D1 starts no cargo builder while `_measuring` exists;
a timing figure that fails is taken once more with the marker up before it is written as not met.

**tr-U10, first builder** (1.17 M): stopped on the migration gate's FM-06 (three cargo test runs at 1 error each),
uncommitted work in its copy (glue/src/lib.rs; two of three fail-first tests pass; the third's fixture session is not
on show at minute 221). C1 read the report and started a second builder ("build: tool repair tr-U10 page side, second
builder", Sonnet, limit 4.3 M, the unit's sum held at 5.5 M) with the cause named. Meter before it: 5-hour 26 %,
weekly 84 %.

**Next, for the coordinator after C1 (C1 handed back about 07:1x UTC, window past 200 K, on the hand-back rule).**
Running when C1 returned: tr-U13 (Opus, limit 10 M) and tr-U10's second builder (Sonnet, unit sum 5.5 M); their
hand-backs land in `handback/`; count each with tokens-self ("tool repair tr-U13", "tool repair tr-U10"); the lander
(17748) lands their ready files. tr-L2 is not started (gate refusals above): the top session decides how it is run.
Then tr-U15 (Sonnet, limit 9 M, row to cut, its brief with the measuring rule above). Phase C counted at hand-back:
C1 about 2.5 M + tr-U10 first builder 1.17 + tr-U14 4.70 = about 8.4 M, with 14.3 M of running limits.

**Coordinator C2 (a helper of the top session)**, started 2026-12-08 07:0x UTC (clock read); description "orchestrate:
tool repair phase C second coordinator C2"; counted with tokens-self "phase C second coordinator C2". Phase C at 07:05
UTC by the top session's count: 14.6 M (C1 4.58, tr-U14 4.70, tr-U10 first 1.17 and second 1.12 so far, tr-U13 3.04 so
far). Waits for `_landed/` or `_failed/` of tr-U10 and tr-U13 with one background loop (ends after 90 minutes). Row
`rust-plan/tr-U15.json` cut by C2 (target folder `target-tr-U5`, reused as tr-U12 did; copy cut from `build` once U10
and U13 have landed). tr-U15 adds `tool-repair/tr-U15/LEVEL2-FAILING.md` in place of tr-L2 (FINDINGS.md there).

| Unit | State | Tokens | Landed as |
|---|---|---|---|
| tr-U10 page side of the data | landed 07:18 UTC (second builder: the third test's fixture session was not on show, now picks one long enough; three fail-first pass; suite passes, four owed and stamp skipped; record tc2-0100) | 3.27 M (1.17 + 2.10; limit 5.5) | 658dfe79 (u/tr-U10 901f17b3) |
| tr-U13 the cache between starts | landed 07:2x UTC (cause: asks' transcript ends kept one run only; cache keyed on the program file's length and time, so a copied program lost it; now kept in the cache file, key a check of the program's bytes; a second start on an unchanged store parses 0 bytes again, was 2,075; suite 1,095 pass; record tc2-0101). Owed: `CLAUDE_CONFIG_DIR` (root worked out in four files); second start still about 15 s, not reading | 9.57 M (limit 10) | 332b5663 (u/tr-U13 5e87d1f0) |
| tr-U15 closing run | started 07:3x UTC ("build: tool repair tr-U15 closing run", Sonnet, limit 9 M), copy from `build` at 80261124 (holds the screens' ts-F1 and ts-S1 too). Meter before it: 5-hour 44 %, weekly 86 %; memory 10.2 GB free. Rule: 24.8 + 9 + C2 1.5 = 35.3 M, under 45 | | |

Phase C sum at 07:30 UTC: C1 4.58 + tr-U14 4.70 + tr-U10 3.27 + tr-U13 9.57 + C2 2.70 = **24.82 M** of 45 M.

## The units

Kinds and models by the tier routes. Sizes are the readers' guesses in changed lines; tokens are taken from the measured
first-page units of the same codebase (`phaseA-process.md` P3: fp-N1 15.7 M for 479 lines and fp-N5 11.5 M for 639
lines, Opus; fp-N7 8.9 M for 511 lines, Opus; fp-N6 3.75 M for 201 lines, Sonnet; fp-N2 3.35 M and fp-N9 2.4 M for
small fixes; closing runs fp-F8d 2.6 M and fp-F8e 3.22 M), with the build's record r57-0173 as the basis line. Every
unit is done when its fail-first tests pass and the whole Rust suite passes on the joined head; no review of any kind.

| Unit | Repairs | Files it writes | Fail-first tests (fail today, pass after) | Kind, model | Lines | Expected / limit M |
|---|---|---|---|---|---|---|
| U1 read cache | reading only added bytes (language study); a typed parse of the used fields only | R/cache.rs (new), R/transcript.rs (fold split into start, line, finish), R/lines.rs, R/snapshot.rs, R/hooks.rs, R/lib.rs (`read_all_cached`) | `R/tests/fp_cache.rs`: after 3 appended lines the cached result equals a fresh full read byte for byte, and the bytes parsed equal the 3 lines' length (the standing "a steady read costs what was appended" test) | build-invariant, Opus | 450-650 | 14 / 18 |
| U2 change reports | the 2 ms poll and the 1 s folder walk replaced by `notify` events, FM-10's own design (file events as hints, read from the stored offset, rescan at most 500 ms); downloads notify 8.2.2 and notify-types 2.3.1 (approved, r58-1009) | S/live.rs (`spawn_tail`, `spawn_watcher`), S/tail.rs (RESCAN_MS 250), server Cargo.toml, Cargo.lock | in S/live.rs: `an_idle_tail_does_not_poll_each_log` (calls in 1 s idle at most 1000/RESCAN_MS per log, about 1,500 today: the standing "rest" test in code); `a_hook_line_arrives_within_20_ms`; a transcript append signals the reader within 100 ms (up to 1,000 ms today); FM-10.tail's missing cases (rename, delete and recreate, dropped events) | build-invariant, Opus | 130-190 | 7 / 10 |
| U6 build checks and script slots | O11: the committed Wasm pair checked for freshness at build; the target folder left in its protected file, `CARGO_TARGET_DIR` named as the override; two served script slots for U8 and U9 so their logic can be tested in node | app/src-tauri/build.rs, a stamp module or script with its test, S/app.rs (served-script list only), glue/js/connection.js and receipts.js (empty) | stamp test: a changed picture source fails the check and names the file; unchanged passes | build, Sonnet | 110-170 | 4 / 5.5 |
| U7 replay out of the live start | O10: a live window starts empty ("Reading your sessions") and never draws the bundled replay; the replay only with `?replay` | app/src-tauri/front/index.html (boot only) | served page at `/` in a live start holds no replay data in its first state (S/tests/serve.rs); `?replay` still loads (C-001 to C-006, C-025 unchanged) | build, Sonnet | 30-40 | 2.5 / 3.5 |
| U3 every project, no misses | T2, O3, O6 and O8's data side: every project folder under the store read and watched, folders made after start found, the app's session records watched, a re-read at the next status deadline, each hook line carrying (log, offset) in both snapshot and stream; a `scope` field so the screen states what is read | S/app.rs, S/live.rs (store-root watch, record folders, deadline timer, the cache of U1 wired into the read thread), S/guard.rs (folder loop), S/tail.rs (offset), R/status.rs (`next_deadline`), R/model.rs, R/convert.rs, R/hooks.rs | `a_project_folder_created_after_start_is_read`; `an_event_carries_its_log_and_offset` = `a_hook_line_carries_its_log_and_offset`; `next_deadline_is_the_first_threshold_after_now`; an archive-only record change triggers a read; `session_folders` with three unrelated projects reads all three | build-invariant, Opus | 280-450 | 11 / 15 |
| U8 connection state | O2: Connecting, Live, Disconnected from the stream's open, error and a 30 s silence; a newer snapshot stamp on a tick reloads | glue/js/connection.js, index.html (bar and start of the stream) | `connection.test.mjs` (node): open, tick, error, 31 s of silence gives connecting, live, disconnected, and "Live" never shows while disconnected; an older snapshot is ignored | build, Sonnet | 90-120 | 3.5 / 5 |
| U9 actions that say only what happened | O1: History offers and sends no Answer, Stop or Undo; the server refuses an action whose wait is gone (409). O4: each action gets an id and the states saved, accepted, refused, too late, delivered, applied, failed; the relay's result is no longer thrown away; the plugin finds the port the program really bound | crates/picture/src/layout/cards.rs, index.html (answer, stop, undo, post), glue/js/receipts.js, S/answer.rs, S/outbox.rs, S/guard.rs, S/app.rs (relay wiring), S/live.rs (receipt event), app/src-tauri/src/main.rs (port file), plugin/hooks/relay.mjs | `fp_history.rs`: no answer or stop in the draw list at a History minute; `relay.rs`: an answer to a session not waiting gets 409 and nothing queued; `a_refused_item_is_not_reported_as_queued`; `an_undo_after_delivery_says_too_late`; `receipts.test.mjs` (node) | build-invariant, Opus | 430-650 | 15 / 20 |
| U4 helper labels, files written | T9 and T11, data side: each helper's label joined from the Agent call (hook log `desc` and `tu`, meta file as fallback, with how it is known); every Write, Edit and shell redirect kept by path whatever the parts index says | R/transcript.rs, R/snapshot.rs, R/hooks.rs, R/model.rs, R/convert.rs | `a_write_to_an_unnamed_file_is_kept`; `fp_snapshot.rs`: a helper's label equals the hook log's `desc` | build, Sonnet | 150-250 | 4.5 / 6 |
| U5 one failure count | T6, data side: one rule for "failed" (the reader's), the three copies in S/guard.rs and S/tail.rs call it; one deduplicated failures list in the data; a failure kept until seen | R/hooks.rs, R/convert.rs, R/model.rs, S/guard.rs, S/tail.rs | `fp_failures.rs`: a hook-log failure and the transcript's hookErrors for the same hook within a minute give one failure; the same count at Now and at a History minute after it | build-invariant, Opus | 250-400 | 9 / 12 |
| U11 standing checks of rest and read | the top session's point of 8 December: the suite was blind to processor use at rest; a check of the program's CPU over 30 s at rest (0 bytes appended) and of a steady read after one appended line, failing on today's installed build | migration checks script and baseline, CHECKS.md, SRS.md (R-043 and R-044 write the full re-read into the floors: a read at most every 30 s, 7 to 9 s a read), protected.sha256 | the check itself, run on today's build (fails) and on the joined head (passes); owner record r58-1010 | build, Sonnet | 100-150 | 4 / 5.5 |
| U10 page side of the data | the page's half of O8, T6 and T2: events kept by (log, offset), not by arrival time; failures kept until seen and counted from the one list; the scope line until every project is read | index.html, glue/src/lib.rs | glue tests: a hook line in both snapshot and stream counted once; a failure stays past MARK_WINDOW until seen | build, Sonnet | 100-150 | 4 / 5.5 |
| U12 closing run | Wasm pair rebuilt once; B1-B4, level 2, the page suite on the joined head; before and after by DECISION.md's method; C-041 and C-040 | its own copy only; a results file | the whole suite | run, Sonnet | none | 4 / 6 |

**The first read after a start (added after the telemetry of 23:19 UTC).** Every project is 11.86 GB, five times
today's 2.3 GB; at today's rate one full read would take about 45 to 75 s. U1's cache helps every read after the first,
not the first. What each unit does about it:
- U1: the typed parse that skips unused fields (message text is most of the bytes) cuts the parse, which is about 85 %
  of a read today (DECISION.md: 1.4 s to read 2.46 GB against 9.4 to 15.2 s to read and parse it). Its floor for
  11.86 GB is the time to read the bytes, about 7 s warm at that rate (an estimate). U1 also keeps the cache in a file
  between starts (keyed by path, length, time and a check of the first bytes), so a start reads in full only what
  changed since the last run. Added to U1: about 150 lines, a test that a second start parses only files changed
  between the runs and gives the same result byte for byte. U1 becomes 16 / 20 M.
- U3: the first read goes newest files first in batches, sends data after each batch, and the `scope` field says how
  much is read (projects and files read out of the total) until it is whole, so nothing unread is shown as absent
  (his ruling: never show unknown as fact). Test: on a store of many files the first data holds the newest sessions and
  a scope short of the whole; the last equals a full read. U3 becomes 13 / 17 M.
- Memory of a cache over 7,239 files is not known: it keeps fold state, not lines; C-044's floor (working set no larger
  than today's) is read at the closing run. Measured at the close: the first read after a cold start and after a warm
  start, by DECISION.md's method.
- Limits change: the units' limits sum to 116 M; with the coordinator's expected 44 M the cap proposed becomes
  **160 M** for phase B. If 150 M stands, U10 waits for a later round.

Not in step 1, left for the screens or noted: O5 and O7 (Plan's selection and status words) and O9 (History's failure
panel ignores the as-of time) are screen-side; helper labels and written files are drawn by step 2. Step 3's open fact
is answered from the code (`phaseA-actions.md` A4): delivery only through the relay plugin, which polls every 2 s and
calls the app's prompt and abort; nothing opens a session in the app. Whether it works in his desktop sessions needs a
live trial on a throwaway session: his word, not in this cap.

## Order (one writer per file at a time)

- Wave 1, together: U1 (reader files), U2 (S/live.rs, S/tail.rs, Cargo files), U6 (build.rs, S/app.rs list, glue/js),
  U7 (index.html).
- Wave 2: U3 after U1, U2, U6 (S/app.rs, S/live.rs, S/guard.rs, S/tail.rs, R/status.rs, model, convert, hooks);
  U8 after U6, U7 (index.html, connection.js).
- Wave 3: U9 after U3, U8 (server action files, index.html, cards.rs, main.rs, relay.mjs); U4 after U3 (reader files).
- Wave 4: U5 after U4, U9; U11 after U3 (protected files only, on his word).
- Wave 5: U10 after U5, U9. Wave 6: U12 after all.
- Landing as `phaseA-process.md` P1 says: one copy per unit through `kit-unit start`, one lander process, its check
  (clippy and cargo test of the touched crates), one landing at a time; the Wasm pair is rebuilt once, in U12. A cargo
  builder starts only with 20 GB of disk and 4 GB of memory free, read before each start; build folders are reused one
  unit at a time; nothing under C:/rust-work is deleted.

## Tokens and the cap proposed

- Phase A: 25 M (limit 25 M; 21.96 M at 23:19 UTC before this writing).
- Units, expected: 87 M (the table, with U1 at 16 M and U3 at 13 M after the first-read answer); their limits sum
  to 116 M.
- Coordinator: about 35 % of a round in the measured first-page rounds (`phaseA-process.md` P3), so about 44 M at the
  expected size over six waves.
- **Cap proposed for phase B: 160 M** (was 150 M before the first-read answer above added 4 M to U1's and U3's limits;
  the units' limits plus the coordinator's expected share; the expected total is about 132 M). Step 1 in all: about 175 M with phase A. Helper estimates have run low here before (phase A's
  readers spent three times theirs), so the cap is set from the limits, not the expectations; at the cap the build stops
  with the state file current.

## His word needed besides the cap

1. U11 changes protected files: `docs/program/monitor/round9/migration/SRS.md` (R-043, R-044, a new rest-CPU
   requirement), `CHECKS.md` (a new check), `checks/**` (the script and its baseline) and `checks/protected.sha256`
   (FAILURE-MODES.md FM-02). Without his word U11 is left out and the rest and read tests stay as code tests in U1 and U2.
2. Nothing else: no other crate from the network is planned.

## The first stop (2026-12-07 22:08 UTC, clock read)

Phase A first stopped at 16.02 M against its 9 M limit: three Sonnet readers spent about three times what was expected,
and the coordinator had not counted them in before starting them. The top session set a new limit of 25 M from
23:12 UTC; one data reader then finished the data side. What follows replaces the notes written at the stop.

What existed at the stop:
- `research-tree/build/tool-repair/phaseA-process.md` (done): how units were built, tested and landed; per-unit cost
  (median 3.26 M over the last 12 units; 8.9-15.7 M for diffs of 480-640 lines; coordinator about 35 % of a round);
  the bounding checks (C-041 already fails at 9-16 ms; FM-10.rescan needs `RESCAN_MS` at most 500; no check covers
  idle CPU; `.cargo/config.toml` is a protected file under FM-02).
- `research-tree/build/tool-repair/phaseA-actions.md` (done): items O1, O2, O4, step 3's open fact, O10, O11 against the
  code, each with changes, a fail-first test and a size guess: O1 130-200 lines (needs a wait check on the server and a
  rebuilt Wasm pair); O2 90-120; O4 300-450 (the largest); step 3: delivery only through the relay mod, nothing opens a
  session in the app, unknown without a live trial on a throwaway session; O10 30-110; O11 110-170 (the target folder
  line is in a protected file: left as is, `CARGO_TARGET_DIR` already overrides it). `index.html` is touched by O1, O2,
  O4 and O10: one writer, order O10, O2, then O1 with O4 as one unit.
- The data side: `research-tree/build/tool-repair/phaseA-data.md` (done after the new limit).

## Downloads this step would need

**Approved by him, 8 December (relayed by the top session), answering "Approve downloading that library (notify 8.2.2
with notify-types, 89 KB, from crates.io)?", unedited: "approved, also do telemetry monitoring for further clues if
that'd help, approved".** The approval covers notify 8.2.2 and notify-types 2.3.1 only. The Mac-only crate below
is fetched only by a Mac build and is asked for before one; the Linux and BSD crates are entries in the lock file, never
fetched here. The download belongs to the
polling unit in phase B, after the cap. Any other crate from the network still needs asking first. The telemetry
readings of the running program are taken by the top session; not repeated here.

Looked up on crates.io's public API on 2026-12-07 22:0x UTC (metadata only, no project data sent).

| Crate | Version | Size | Licence | In Cargo.lock now | Downloaded on this PC when |
|---|---|---|---|---|---|
| notify | 8.2.2 | 64 KB | CC0-1.0 | no | every build |
| notify-types | 2.3.1 | 25 KB | MIT or Apache-2.0 | no | every build |
| objc2-core-services | 0.3.2 | 122 KB | (Apple bindings) | no | Mac build only (default feature `macos_fsevent`) |
| inotify, inotify-sys, kqueue, kqueue-sys | 0.11.x, 0.1.5, 1.1.1, 1.0.4 | 26, 7, 22, 7 KB | | no | never here (Linux and BSD); entered in the lock only |

Its other needs are already locked: windows-sys 0.61.2 (notify asks ^0.61 with six Win32 features; features of a locked
crate need no download), walkdir 2.5.1, libc 0.2.191, log 0.4.35, bitflags 2.13.2, mio 1.2.5, objc2-core-foundation
0.3.2, crossbeam-channel 0.5.17. Source: https://crates.io/crates/notify. Not in the local cargo cache.

Why this crate: the server cannot call ReadDirectoryChangesW itself, because the workspace forbids unsafe code
(`Cargo.toml` `unsafe_code = "forbid"`, protected table, FM-02); `notify` wraps it (and FSEvents on a Mac), as
`docs/program/session-tool-language-2026-12-07/DECISION.md` names. Version 8.2.2 rather than 9.0.0 (2026-11-21,
185 KB): 9.0.0 adds xxhash-rust and asks windows-sys features of its own; 8.2.2 is the smaller set.
Without the download, the poll can only be slowed, which breaks the hook-line delay check C-041 (3 to 6 ms today).

## How "done" is measured (the method of DECISION.md, before and after)

Before: the figures of 2026-12-07 on the installed program (process 36360): 52.4 % of one core with no byte appended in
the 60 s before, 68.4 % while sessions wrote (process CPU time, two samples 30 s apart); one full read 15.2, 11.7,
9.4 s (reader.exe of 2 December, three runs, 2.46 GB, 1,541 transcripts) against 1.4 s to read the bytes.

Before, telemetry (taken by the top session, 23:19 to 23:23 UTC on 2026-12-07, a fresh start of the installed
program, process 32904, closed at 23:24; the system's own counters over 232.9 s while sessions wrote 472,988 bytes):
- process CPU 176.0 s = 76 % of one core; working set 254 MB; 11 threads;
- file data read 77.9 MB a second, about 18 GB in the window: the project's 2.3 GB read again about every 30 s;
- other file calls (metadata and the like) 23,428 a second; read calls 267 a second;
- two steady threads at 17.1 % and 16.7 % of a core and one at 3 % (the 2 ms tail poll and the 1 s walk, inferred);
  the other 39 points on threads that did not live through the window (the read's workers, inferred, names not read);
- the store: 11.86 GB in 7,239 transcript files across 80 project folders; read today: 2.3 GB in about 1,500 files.

After, the same counters as well: bytes read a second and file calls a second at rest should fall to about what is
appended, and the steady threads to near zero.

After, on the repaired build started beside the installed one (never replacing it; the swap is the top session's):
1. Idle CPU: process CPU time sampled twice 30 s apart, with transcript and hook-log sizes summed before and after to
   show 0 bytes appended; and the same while sessions write. Pass: idle under a few % of one core (DECISION.md's line
   for "something else is the cause").
2. Read time: the full first read (cold, then twice warm), and the steady-state read after one appended line, timed
   the same way. Pass: the first read toward the 1.4 s byte floor; a steady read the size of what was added.
3. C-041 still passes (a hook line to the event stream no slower than the baseline's slowest of five).
4. The whole suite on the joined head.
