# RUN 0.5: stage 0 counts over all transcripts on this Mac (PARTIAL, checkpoint)

CHECKPOINT: done = reader (0.2 snapshot), count (6) routing, groups E-nomap and A-twin (counts 4, 5 and replay 3) and the
tiny bookingdesk folder of group B. NOT done = group B-kit (kit + harness-engineering folders: names_run on the kit folder
running, ~20 of ~58 maps built, ~16 min and ~1.8 GB per map), group C-workrc, group D-fomi. The driver
`~/ctree-build/out-run/driver.py` was left running in the background under caffeinate (`python3 out-run/driver.py`);
it carries on B, C, D in order, skips groups with `out-run/done/<group>`, kills a step if free disk < 42 GB
(`logs/diskguard.txt`), and clears a group's maps after it ends. To resume after a stop: `cd ~/ctree-build && nohup caffeinate -i python3 out-run/driver.py &`
(a half-done group restarts; finished maps are cached). Progress: `out-run/logs/status.txt`.

## Snapshot
Transcripts read 2026-12-03T17:40:54Z. Reader (0.2) in image, network off: exit 0, 26 s; files read 733, with calls 732, calls 79,567,
synthetic skipped 159, other parse failures 0. Output `out-run/reader/{calls,sessions}.jsonl, counts.json` (all count 1, 2, 7, D11, catalog p are in counts.json).

## Pairs and cost (before any map building)
Distinct (store, commit) pairs the names runner asks for: Twin-ai 20, harness-engineering-kit 58 (harness-engineering is mapped from it),
clinic-lite 3, fomi-frontend 851, fomi-backend 311, campusmind-frontend 300, Classbuddy-Revamp 38, campusmind-admin-panel 1: 1,582 in all.
Measured: Twin-ai ~28 s and ~0.12 GB per map; kit ~16 min and ~1.8 GB per map (slower than NOTES' 2.5 min). fomi-frontend/backend first maps 96 MB / 28 MB.
Estimate for D (1,162 maps): disk likely 60-100 GB, time many hours to days; B remaining ~38 maps = ~10 h and ~70 GB. Free disk now ~128 GB.
Groups: E (5 folders without a map), A (Twin-ai + home folder), B (bookingdesk, kit, harness-engineering), C (work-rc), D (fomi-frontend). Counts 4/5 are run per folder (`--prefix=<folder>/`),
so repeats-across-jobs (5c) and percentiles are per folder, not merged; replay per group.

## Runners (exit 0 unless noted; seconds)
- reader: 0, 26 s.  count 6 routing: 0, 20 s, `routing.json`: 693 files (helper 559, main 134); W* helper 128,708 and main 133,532 tokens.
- E-nomap: names_run x5: 0, 15 s each; replay: 0, 15 s; replay tallies bash:command-found 82, command-missing 0, no-command 0, transcript-unreadable 0 (absent = 0); resolve:unknown 325; needs 49.
- A-twin: names_run `-Users-eash` 0, 15 s; Twin-ai folder 0, ~195 s (20 maps opened, 0 map errors); replay 0, 45 s.
  replay tallies: bash:command-found 867, missing 0, no-command 0, unreadable 0; map:ok 3; resolve reflog 1069, before-reflog 48, unknown 274; needs 120 (39 counted).
- B-kit: bookingdesk names_run 0, 1 s. kit folder names_run: RUNNING at checkpoint.
Files: `names/<group>-<n>.json`, `replay/<group>/replay-{counts.json,needs.jsonl,catalog.jsonl}`, logs in `logs/`.

## Totals (numbers only)
Count 4, Twin-ai folder (names_4): 486 calls with acts, 1 job. bash group: 255 acts, 209 checked, exists 157, made 17, missing 35 (16.7 per 100 checked, 7.2 per 100 calls), outside 46, transcript not-found 0, nearest offered 25, corrected 2.
file group: 52 acts, 41 checked, exists 38, made 3, missing 0, outside 11, not-found 0. missing|notfound is 0 here, so h is a floor with no support from this folder alone; the
other folders are unknown.
Count 5, Twin-ai folder: 20 maps opened, places distinct 25 / known 20 / unknown language 2 / absent 3; users p50 40; co-use pairs 13 (near order 2, linked only 6, far 5; not adjacent in order 11), repeated 0.
Count 3, Twin-ai + home (replay A): counted needs 39: place true 12 / false 27; reach true 9 / unknown 30 / false 0; handles true 0 / false 39.
Unknown, never counted: folders harness-engineering-kit, harness-engineering, work-rc (campusmind-frontend, Classbuddy-Revamp), fomi-frontend (with fomi-backend) for counts 3, 4, 5.

DONE 2026-12-04T01:16:47Z

## Resumed 4 Dec (not finished; the DONE line above was for the partial run)

- 05:40 UTC: driver v2 started (`out-run/driver.py`; v1 kept as `driver-v1.py`), build `bd03bc09` (ct-onecommit: `names_run --one-commit`, one commit per transcript for counts 4 and 5; the replay already used one commit per session).
- Groups B-kit, C-workrc and D-fomi run side by side (at most 3 containers; Docker has 4 CPUs and 8 GB). A-twin's names counts run again under the same rule (group `A-twin-1c`); its replay stands. E-nomap needs no maps and stands.
- The per-act names outputs of v1 (`A-twin-0`, `A-twin-1`, `B-kit-0`) are kept in `names/percommit/` to measure what the one-commit rule changes.
- Start: 147.6 GB free, 28 maps cached (18.6 GB). Disk guard stops a step below 42 GB free; a group is marked done only if every step exits 0 and none was stopped.
- Resume after a stop: `cd ~/ctree-build && nohup python3 -c 'import os; os.setsid(); os.execvp("caffeinate", ["caffeinate", "-i", "python3", "out-run/driver.py"])' > out-run/logs/driver.log 2>&1 < /dev/null &` (own process group, so closing Claude Code does not stop it; skips groups with `done/<group>`). 05:41-06:44 UTC the run was down: it died with the Claude Code session and was restarted this way.
- 07:12 UTC ("split fomi"): a 4th container (`prebuild_fomi.py`, fills the maps cache with fomi's maps from the end of `pairs-onecommit.json`) was killed for memory (Docker machine 8 GB, about 1.1 GB free; other containers hold most of it). `start_prebuild_when_room.sh` (own process group) starts it once at most 2 count containers run and 2.5 GB is free; log `logs/prebuild-waiter.log`, its own log `logs/prebuild-fomi.log`. B-kit folder 1 (harness-engineering-kit) ended exit 0 in 1350 s.
- 07:25-07:35 UTC: killed for memory (exit 137, kernel OOM; the Docker machine's 8 GB was shared with 5-6 SonarQube MCP containers at 0.35-0.9 GB each): `names-B-kit-2` (harness-engineering, 1080 s, no map of it built), `names-D-fomi-0` (2730 s), `replay-D-fomi` (315 s). B-kit and D-fomi ended INCOMPLETE; their finished maps are kept (125 maps, 35 GB). A-twin-1c ended ok (07:36); replay-B-kit exit 0 (1245 s).
- 07:48 UTC: the user closed the SonarQube containers (5.7 GB free after). Driver: `.tmp` cleanup only when no ctree container runs; groups can be named on the command line; maps cleared only when every group has `done/`. 07:49: `driver.py D-fomi` started (own process group) beside C-workrc and the fomi prebuild (which started 07:47:31); `driver.py B-kit` queued to start when the first driver (C-workrc) ends. Logs `logs/driver-fomi.log`, `logs/driver-kit.log`.
- 08:09:43 UTC: piece 1.3 landed on `build` (`2ca29b30`) in `_landing`, the copy the run mounts as `/w`. Steps started after that read it; steps already running keep the code they imported. The change to `maps/core.py` only moves code into `_out_path` and `_store` (same checks, same cache path and temp name, same atomic write; checked by diff against `bd03bc09`), and `counts/` is unchanged, so the counts' rules are the same before and after.
- 08:28 UTC: fomi slowed to about 12 minutes per map per builder (4 maps in 25 min with two builders). Measured: SQLite writes to the shared folder (virtiofs) 10.8 s against 2.1 s on Docker's own disk (5x); git blob reads 5.7 s against 3.8 s (1.5x). 08:31: prebuild v2 (`prebuild_fomi.py`; v1 log kept as `logs/prebuild-fomi-v1.log`) builds each map with the landed `map_at` into a container-local folder (`CTREE_MAPS_DIR`), then copies it into the shared cache and swaps it in atomically. Map contents are the same code's output; only where the file is first written changes.
- 08:45 UTC: prebuild v2 timed at 169-244 s per fomi map (was about 12 minutes). fomi: 56 maps built, 124 to build, 51 whose worktree folders no longer exist (left unknown). A second prebuild (`prebuild_fomi.py harness-engineering`, log `logs/prebuild-kit.log`) builds the B-kit rerun's maps (harness-engineering is mapped from the kit clone, BUILD_FROM) the same way before that rerun starts.
- 08:46 UTC: the kit prebuild found nothing to build: of 53 (repository, commit) pairs, 29 maps cached and 24 unavailable (harness-engineering commits absent from the kit clone it is mapped from; those counts stay unknown). A third prebuild (`prebuild_fomi.py /work-rc/`, log `logs/prebuild-workrc.log`) fills work-rc's maps the same way.
- 08:47 UTC: the work-rc prebuild ended (70 pairs: 6 built, 64 cached, 0 unavailable; 4.5 min). 08:50: a second fomi prebuild (`prebuild_fomi.py /fomi- fwd`, log `logs/prebuild-fomi2.log`) walks the list forward, meeting the first midway.

## Final (all groups)

All six groups ended exit 0. `ALL DONE; maps cleared` at 2026-12-04T12:10:45Z (`logs/status.txt`). Earlier sections above stay as history; where they disagree with this section, this section stands. Snapshot of the transcripts is still the 0.2 reader run of 2026-12-03T17:40:54Z (732 files, 79,567 calls, in `reader/`). Counts 4 and 5 are run per folder (`--prefix=<folder>/`), so repeats-across-jobs and percentiles are per folder and not merged. Names counts run under the one-commit rule (`names_run --one-commit`), except group E-nomap (no maps involved; its steps stand from the first run).

### 1. Final steps (each step's last successful run, from `logs/status.txt`)

| group | step | exit | seconds | output file (under `out-run/`) |
|---|---|---|---|---|
| E-nomap | names-E-nomap-0 | 0 | 15 | names/E-nomap-0.json |
| E-nomap | names-E-nomap-1 | 0 | 15 | names/E-nomap-1.json |
| E-nomap | names-E-nomap-2 | 0 | 15 | names/E-nomap-2.json |
| E-nomap | names-E-nomap-3 | 0 | 15 | names/E-nomap-3.json |
| E-nomap | names-E-nomap-4 | 0 | 15 | names/E-nomap-4.json |
| E-nomap | replay-E-nomap | 0 | 15 | replay/E-nomap/replay-{counts.json,needs.jsonl,catalog.jsonl} |
| A-twin (replay) | replay-A-twin | 0 | 45 | replay/A-twin/replay-{counts.json,needs.jsonl,catalog.jsonl} |
| A-twin-1c | names-A-twin-1c-0 | 0 | 60 | names/A-twin-0.json |
| A-twin-1c | names-A-twin-1c-1 | 0 | 15 | names/A-twin-1.json |
| B-kit | names-B-kit-0 | 0 | 15 | names/B-kit-0.json |
| B-kit | names-B-kit-1 | 0 | 30 | names/B-kit-1.json |
| B-kit | names-B-kit-2 | 0 | 120 | names/B-kit-2.json |
| B-kit | replay-B-kit | 0 | 135 | replay/B-kit/replay-{counts.json,needs.jsonl,catalog.jsonl} |
| C-workrc | names-C-workrc-0 | 0 | 9003 | names/C-workrc-0.json |
| C-workrc | replay-C-workrc | 0 | 4231 | replay/C-workrc/replay-{counts.json,needs.jsonl,catalog.jsonl} |
| D-fomi | names-D-fomi-0 | 0 | 11688 | names/D-fomi-0.json |
| D-fomi | replay-D-fomi | 0 | 4006 | replay/D-fomi/replay-{counts.json,needs.jsonl,catalog.jsonl} |

Not final (superseded, kept as history): names-A-twin-0 and -1 of 3 Dec (old rule; copies in `names/percommit/`), the B-kit-0 of 3 Dec (same), names-B-kit-2, names-D-fomi-0 and replay-D-fomi killed with exit 137 on 4 Dec 07:25-07:35, and the first replay-B-kit (exit 0, 1245 s, 07:45; rerun at 10:25 with the full set of maps). Reader (exit 0, 26 s, `reader/`) and count 6 routing (exit 0, 20 s, `routing.json`) are from 3 Dec and stand. The `names_run` output in A-twin-0/1.json and B-kit-0.json is the one-commit version; the old versions are in `names/percommit/`.

Maps cache at the end: 328 maps, 50.5 GB before clearing; free disk 117.5 GB at the last step, 132.5 GB after clearing. Lowest free disk seen in the final steps: 117.5 GB (no DISKGUARD line in status.txt).

### 2. Per repository: (repository, commit) pairs asked, mapped, not mapped

Source: `pairs-onecommit.json` (357 pairs over 67 stores, one commit per transcript), `logs/prebuild-*.log`, the `maps` / `map_errors` tallies in the counts files. Worktree stores (`fomi-*-wt`, `fomi-backend/.worktrees`) are added to their repository. "mapped" = a map existed for the pair (built or cached); no map is kept now (cache cleared).

| repository | pairs asked | mapped | not mapped | reason |
|---|---|---|---|---|
| Twin-ai | 3 | 3 | 0 | none (replay map:ok 3, no unavailable; names maps opened 2, errors 0) |
| harness-engineering-kit | 22 | 22 | 0 | none (all 22 commits present in the kit clone) |
| harness-engineering-kit-v2 | 1 | 1 | 0 | none |
| clinic-lite | 3 | 3 | 0 | own git folder, mapped there |
| harness-engineering | 27 | 3 | 24 | commit absent from the kit clone its maps are built from (checked now with `git cat-file` on the clone: 24 of 27 absent) |
| fomi-frontend (+ its worktrees) | 162 | 143 | 19 | worktree folder no longer exists |
| fomi-backend (+ its worktrees) | 69 | 37 | 32 | worktree folder no longer exists |
| campusmind-frontend | 23 | 23 | 0 | none |
| Classbuddy-Revamp | 12 | 12 | 0 | none |
| campusmind-admin-panel | 1 | 1 | 0 | none |
| work-rc worktree folders (be-2024-review 1, be-cmacc83 7, be-mcp-display-name 4, fe-2062-review 1, fe-2075-headers 2, fe-2096-packages 2, fe-mcp-display-name 5, fe-pr277 1, fe-pr292 1, fe-review-dash 2, fe-sec-headers 1, fe-security 2, fe-show-tags 1, fe-xss 4) | 34 | 34 | 0 | none |
| all | 357 | 282 | 75 | 51 fomi + 24 harness-engineering (the two known reasons, confirmed: both match exactly) |

Prebuild results (these cover groups D, B-kit, C): fomi list 231 pairs: backward walk (`prebuild-fomi.log`) built 46, cached 134, unavailable 51; forward walk (`prebuild-fomi2.log`) built 51, cached 129, unavailable 51; the first version (`prebuild-fomi-v1.log`) was stopped after 20 pairs, built 1. Map building went from about 12 minutes per fomi map to 110-410 s (median about 140 s) once built in the container's own disk. B-kit list: 53 pairs, built 0, cached 29, unavailable 24. work-rc list: 70 pairs, built 6, cached 64, unavailable 0, 4.5 minutes. Twin-ai (3 pairs) had no prebuild log.

What the counts files themselves record: names maps opened by folder file: A-twin-0 1, A-twin-1 1, B-kit-0 1, B-kit-1 29, B-kit-2 10, C-workrc-0 70, D-fomi-0 173, E-nomap 0 (sum 285). `map_errors` (all `MapUnavailable`): B-kit-0 1, B-kit-1 3, B-kit-2 24 (sum 28), none elsewhere. Replay tallies: `map:ok` / `map:unavailable`: A-twin 3/0, B-kit 39/26, C-workrc 90/0, D-fomi 181/0, E-nomap 0/0. These tallies are not distinct maps (a map is counted again each time a session uses it), so they do not equal the pair counts. Two differences I could not explain from the files: fomi has 180 mappable pairs but 173 maps opened by names (and 181 by replay tally); and 4 `MapUnavailable` in B-kit-0 and B-kit-1 on top of the 24 in B-kit-2.

### 3. Top-level totals of every counts file (numbers only)

Group columns: E-nomap, A-twin-1c (home folder + Twin-ai), B-kit (bookingdesk + kit + harness-engineering), C-workrc, D-fomi (fomi-frontend folder, which also holds fomi-backend work). Sums in "ALL" add per-folder files; counts add, shares and percentiles do not (they are listed per file instead). Cells that say n/a have no checked acts. A `jobs` count added across folders counts a job once per folder that holds it.

Which fields cannot be summed over groups: all percentiles (p50, p90, p99), `max`, all `*_share` values and `*_per_100_*` values (ALL rows recompute them from the summed counts instead), `seconds`, `c` and `p_session` / `p_call` in the catalog files, the `W*`, `g`, `F`, `R`, `p_lapse` constants of count 6, and the reader's median / p90 values. `places.distinct` is added per folder: a place seen from two folders counts twice (cannot tell from the files).

#### Count 4 (names_4), sums over the folders of a group; the whole line is counts, summable
| field | E-nomap | A-twin-1c | B-kit | C-workrc | D-fomi | ALL |
|---|---|---|---|---|---|---|
| calls_with_acts | 190 | 1003 | 4778 | 19771 | 50088 | 75830 |
| jobs | 28 | 6 | 57 | 13 | 3 | 107 |
| jobs_with_missing | 0 | 2 | 36 | 9 | 1 | 48 |
| jobs_with_notfound_result | 0 | 0 | 3 | 1 | 2 | 6 |
| maps_opened | 0 | 2 | 40 | 70 | 173 | 285 |
| map_errors (sum of entries) | 0 | 0 | 28 | 0 | 0 | 28 |
| bash.acts | 46 | 570 | 3240 | 13382 | 29953 | 47191 |
| bash.checked | 0 | 439 | 1256 | 6945 | 25659 | 34299 |
| bash.exists | 0 | 234 | 472 | 3409 | 8428 | 12543 |
| bash.made | 0 | 57 | 318 | 2189 | 10234 | 12798 |
| bash.missing | 0 | 148 | 466 | 1347 | 6997 | 8958 |
| bash.outside | 46 | 131 | 703 | 6437 | 4294 | 11611 |
| bash.missing|notfound | 0 | 0 | 0 | 3 | 14 | 17 |
| bash.missing|other | 0 | 148 | 466 | 1344 | 6983 | 8941 |
| bash.notfound_by_result | 0 | 0 | 4 | 11 | 57 | 72 |
| bash.nearest_offered | 0 | 135 | 221 | 719 | 3304 | 4379 |
| bash.corrected | 0 | 3 | 24 | 67 | 126 | 220 |
| file.acts | 80 | 69 | 865 | 2049 | 2875 | 5938 |
| file.checked | 0 | 42 | 351 | 794 | 1637 | 2824 |
| file.exists | 0 | 34 | 137 | 616 | 714 | 1501 |
| file.made | 0 | 8 | 193 | 168 | 653 | 1022 |
| file.missing | 0 | 0 | 21 | 10 | 270 | 301 |
| file.outside | 80 | 27 | 220 | 1255 | 1238 | 2820 |
| file.missing|notfound | 0 | 0 | 0 | 0 | 9 | 9 |
| file.missing|other | 0 | 0 | 21 | 10 | 261 | 292 |
| file.notfound_by_result | 0 | 0 | 0 | 5 | 18 | 23 |
| file.nearest_offered | 0 | 0 | 3 | 10 | 121 | 134 |
| file.corrected | 0 | 0 | 2 | 0 | 5 | 7 |
| path.acts | 60 | 0 | 0 | 0 | 2 | 62 |
| path.checked | 0 | 0 | 0 | 0 | 0 | 0 |
| path.outside | 60 | 0 | 0 | 0 | 2 | 62 |
| path.notfound_by_result | 0 | 0 | 0 | 0 | 0 | 0 |
| bash: missing per 100 checked (recomputed) | n/a | 33.71 | 37.1 | 19.4 | 27.27 | 26.12 |
| bash: (missing|notfound) per 100 checked (count 4, recomputed) | n/a | 0.0 | 0.0 | 0.043 | 0.055 | 0.05 |
| file: missing per 100 checked (recomputed) | n/a | 0.0 | 5.98 | 1.26 | 16.49 | 10.66 |
| file: (missing|notfound) per 100 checked (count 4, recomputed) | n/a | 0.0 | 0.0 | 0.0 | 0.55 | 0.319 |

#### Count 5 (reach_5), per-folder numbers added over a group. Not summable (kept per group, folder by folder not merged): users/users_share/exposed_share/widest_name percentiles and max
| field | E-nomap | A-twin-1c | B-kit | C-workrc | D-fomi | ALL |
|---|---|---|---|---|---|---|
| jobs | 28 | 6 | 57 | 13 | 3 | 107 |
| maps_opened | 0 | 2 | 40 | 70 | 173 | 285 |
| places.distinct | 0 | 18 | 131 | 373 | 881 | 1403 |
| places.known | 0 | 13 | 20 | 283 | 313 | 629 |
| places.unknown_language | 0 | 1 | 45 | 14 | 84 | 144 |
| places.absent_from_map | 0 | 4 | 66 | 76 | 484 | 630 |
| co_use.occurrences | 0 | 13 | 65 | 2003 | 651 | 2732 |
| co_use.distinct_pairs | 0 | 13 | 61 | 2003 | 651 | 2728 |
| co_use.near_order | 0 | 2 | 47 | 406 | 261 | 716 |
| co_use.linked_only | 0 | 6 | 8 | 833 | 202 | 1049 |
| co_use.far | 0 | 5 | 10 | 764 | 188 | 967 |
| co_use.not_adjacent_in_order | 0 | 11 | 18 | 1597 | 390 | 2016 |
| co_use.not_adjacent_in_order_or_links | 0 | 5 | 10 | 764 | 188 | 967 |
| co_use.repeated | 0 | 0 | 4 | 0 | 0 | 4 |
| co_use.pairs_in_2plus_jobs | 0 | 0 | 2 | 0 | 0 | 2 |
| users_share.n | 0 | 13 | 20 | 283 | 313 | 629 |
| users_share.ge_0.05 | 0 | 1 | 4 | 21 | 1 | 27 |
| users_share.ge_0.1 | 0 | 0 | 4 | 6 | 1 | 11 |
| users_share.ge_0.25 | 0 | 0 | 1 | 0 | 0 | 1 |
| users_share.ge_0.5 | 0 | 0 | 0 | 0 | 0 | 0 |
| exposed_share.ge_0.05 | 0 | 0 | 2 | 0 | 0 | 2 |
| exposed_share.ge_0.1 | 0 | 0 | 0 | 0 | 0 | 0 |
| exposed_share.ge_0.25 | 0 | 0 | 0 | 0 | 0 | 0 |
| exposed_share.ge_0.5 | 0 | 0 | 0 | 0 | 0 | 0 |
| widest_name_share.ge_0.05 | 0 | 1 | 6 | 19 | 1 | 27 |
| widest_name_share.ge_0.1 | 0 | 0 | 3 | 5 | 1 | 9 |
| widest_name_share.ge_0.25 | 0 | 0 | 1 | 0 | 0 | 1 |
| widest_name_share.ge_0.5 | 0 | 0 | 0 | 0 | 0 | 0 |

Per-folder step values that cannot be added (one group, one folder file each; p50 / p90 / max): 
- E-nomap-0: users n 0 p50 None p90 None max None; widest_name p50 None p90 None max None; users_share max None; exposed_share max None; places known 0
- E-nomap-1: users n 0 p50 None p90 None max None; widest_name p50 None p90 None max None; users_share max None; exposed_share max None; places known 0
- E-nomap-2: users n 0 p50 None p90 None max None; widest_name p50 None p90 None max None; users_share max None; exposed_share max None; places known 0
- E-nomap-3: users n 0 p50 None p90 None max None; widest_name p50 None p90 None max None; users_share max None; exposed_share max None; places known 0
- E-nomap-4: users n 0 p50 None p90 None max None; widest_name p50 None p90 None max None; users_share max None; exposed_share max None; places known 0
- A-twin-0: users n 1 p50 28 p90 28 max 28; widest_name p50 23 p90 23 max 23; users_share max 0.01; exposed_share max 0.0; places known 1
- A-twin-1: users n 12 p50 10 p90 41 max 182; widest_name p50 12 p90 43 max 183; users_share max 0.06; exposed_share max 0.0; places known 12
- B-kit-0: users n 0 p50 None p90 None max None; widest_name p50 None p90 None max None; users_share max None; exposed_share max None; places known 0
- B-kit-1: users n 15 p50 224 p90 373 max 1177; widest_name p50 324 p90 396 max 1144; users_share max 0.14; exposed_share max 0.01; places known 15
- B-kit-2: users n 5 p50 4 p90 13 max 13; widest_name p50 3 p90 10 max 10; users_share max 0.33; exposed_share max 0.06; places known 5
- C-workrc-0: users n 283 p50 1 p90 17 max 586; widest_name p50 0 p90 48 max 582; users_share max 0.18; exposed_share max 0.01; places known 283
- D-fomi-0: users n 313 p50 3 p90 32 max 356; widest_name p50 1 p90 25 max 347; users_share max 0.12; exposed_share max 0.01; places known 313

#### Count 3 (replay), per group and summed; counts add. `routes` cells are true / false / unknown (true_tok in brackets)
| field | E-nomap | A-twin-1c | B-kit | C-workrc | D-fomi | ALL |
|---|---|---|---|---|---|---|
| counted needs (all) | 41 | 39 | 417 | 2134 | 3966 | 6597 |
|   of which error-again | 2 | 0 | 28 | 141 | 616 | 787 |
|   of which reread | 39 | 39 | 389 | 1993 | 3350 | 5810 |
| tok (all counted needs) | 47435 | 32545 | 821894 | 3457706 | 5081797 | 9441377 |
| tok_x_calls_left | 661411 | 5234484 | 36188349 | 286697976 | 558754880 | 887537100 |
| place: true | 13 | 12 | 82 | 452 | 582 | 1141 |
| place: false | 28 | 27 | 335 | 1682 | 3384 | 5456 |
| place: unknown | 0 | 0 | 0 | 0 | 0 | 0 |
| place: true_tok | 12093 | 9067 | 176198 | 713997 | 671276 | 1582631 |
| reach: true | 0 | 9 | 30 | 480 | 373 | 892 |
| reach: false | 41 | 0 | 127 | 913 | 1117 | 2198 |
| reach: unknown | 0 | 30 | 260 | 741 | 2476 | 3507 |
| reach: true_tok | 0 | 7729 | 72065 | 911084 | 485192 | 1476070 |
| handles: true | 2 | 0 | 28 | 141 | 616 | 787 |
| handles: false | 39 | 39 | 389 | 1993 | 3350 | 5810 |
| handles: unknown | 0 | 0 | 0 | 0 | 0 | 0 |
| handles: true_tok | 19 | 0 | 4673 | 17664 | 71635 | 93991 |
| tmpl: true | 2 | 0 | 28 | 141 | 616 | 787 |
| tmpl: false | 39 | 39 | 389 | 1993 | 3350 | 5810 |
| tmpl: unknown | 0 | 0 | 0 | 0 | 0 | 0 |
| tmpl: true_tok | 19 | 0 | 4673 | 17664 | 71635 | 93991 |
| ctx: true | 0 | 0 | 11 | 17 | 81 | 109 |
| ctx: false | 41 | 39 | 406 | 2117 | 3885 | 6488 |
| ctx: unknown | 0 | 0 | 0 | 0 | 0 | 0 |
| ctx: true_tok | 0 | 0 | 965 | 2418 | 11847 | 15230 |
| place+reach: true | 13 | 16 | 100 | 765 | 832 | 1726 |
| place+reach: false | 28 | 0 | 114 | 797 | 1016 | 1955 |
| place+reach: unknown | 0 | 23 | 203 | 572 | 2118 | 2916 |
| place+reach: true_tok | 12093 | 13081 | 235498 | 1337001 | 1025098 | 2622771 |

unused share per budget (delivered but not used; 1 - used/delivered; ALL recomputed from summed delivered and used). Cells: group share; last column ALL share (delivered, used)
| field | E-nomap | A-twin-1c | B-kit | C-workrc | D-fomi | ALL |
|---|---|---|---|---|---|---|
| all/ids@0.001/1000 | 0.7812 | 0.8145 | 0.8392 | 0.8569 | 0.9046 | 0.8916 (26549, 2878) |
| all/ids@0.001/2500 | 0.5556 | 0.8258 | 0.8305 | 0.8388 | 0.9024 | 0.8849 (33127, 3812) |
| all/ids@0.001/500 | 0.7778 | 0.8125 | 0.8815 | 0.8811 | 0.9143 | 0.9056 (20396, 1926) |
| all/ids@0.001/inf | 0.5435 | 0.8447 | 0.7979 | 0.8345 | 0.907 | 0.8866 (38416, 4358) |
| all/ids@0.003/1000 | 0.7812 | 0.8145 | 0.8392 | 0.8861 | 0.942 | 0.9297 (42163, 2964) |
| all/ids@0.003/2500 | 0.5556 | 0.8258 | 0.8305 | 0.8719 | 0.9412 | 0.926 (53622, 3966) |
| all/ids@0.003/500 | 0.7778 | 0.8125 | 0.8815 | 0.9065 | 0.9476 | 0.9386 (32181, 1975) |
| all/ids@0.003/inf | 0.5435 | 0.8447 | 0.7979 | 0.869 | 0.9478 | 0.9314 (66427, 4554) |
| all/ids@0.01/1000 | 0.7812 | 0.8145 | 0.8649 | 0.9307 | 0.9664 | 0.9588 (75000, 3090) |
| all/ids@0.01/2500 | 0.5556 | 0.8258 | 0.8517 | 0.9215 | 0.9672 | 0.9578 (97842, 4128) |
| all/ids@0.01/500 | 0.7778 | 0.8125 | 0.9003 | 0.9434 | 0.9705 | 0.9648 (57952, 2042) |
| all/ids@0.01/inf | 0.5435 | 0.8447 | 0.8223 | 0.9244 | 0.9743 | 0.9653 (139135, 4832) |
| all/ids@0.03/1000 | 0.7812 | 0.8452 | 0.9271 | 0.9518 | 0.9753 | 0.97 (104817, 3148) |
| all/ids@0.03/2500 | 0.5556 | 0.8565 | 0.9204 | 0.9454 | 0.9757 | 0.9691 (137362, 4242) |
| all/ids@0.03/500 | 0.7778 | 0.8438 | 0.9467 | 0.9608 | 0.9786 | 0.9747 (81826, 2074) |
| all/ids@0.03/inf | 0.5435 | 0.8781 | 0.9019 | 0.9509 | 0.9825 | 0.9766 (219205, 5122) |
| place/1000 | 0.7619 | 0.5366 | 0.6969 | 0.7392 | 0.7821 | 0.7662 (7597, 1776) |
| place/2500 | 0.4706 | 0.5 | 0.6684 | 0.7149 | 0.7697 | 0.7478 (9598, 2421) |
| place/500 | 0.75 | 0.5357 | 0.7817 | 0.7895 | 0.8144 | 0.8054 (5379, 1047) |
| place/inf | 0.4571 | 0.4915 | 0.6364 | 0.7015 | 0.763 | 0.7368 (10349, 2724) |

replay maps tallies (summed; absent = 0):
| field | E-nomap | A-twin-1c | B-kit | C-workrc | D-fomi | ALL |
|---|---|---|---|---|---|---|
| bash:command-found | 82 | 867 | 4166 | 17407 | 40693 | 63215 |
| bash:command-missing | 0 | 0 | 0 | 0 | 2 | 2 |
| bash:no-command | 0 | 0 | 0 | 0 | 2 | 2 |
| map:ok | 0 | 3 | 39 | 90 | 181 | 313 |
| map:unavailable | 0 | 0 | 26 | 0 | 0 | 26 |
| resolve:before-reflog | 0 | 48 | 117 | 12866 | 40242 | 53273 |
| resolve:reflog | 0 | 1069 | 7075 | 4728 | 19128 | 32000 |
| resolve:unknown | 325 | 274 | 1573 | 14655 | 14949 | 31776 |

replay needs by class (summed; first-field classes):
error-again|job|changed=False|in_repo=False=10; error-again|job|changed=False|in_repo=True=541; error-again|repo|changed=False|in_repo=False=12; error-again|repo|changed=False|in_repo=True=24; error-again|session|changed=False|in_repo=False=99; error-again|session|changed=False|in_repo=True=101; error-again|window|changed=False|in_repo=False=95; error-again|window|changed=False|in_repo=True=208; reread|job|changed=False|in_repo=True=2427; reread|job|changed=None|in_repo=False=854; reread|job|changed=None|in_repo=True=1538; reread|job|changed=True|in_repo=False=64; reread|job|changed=True|in_repo=True=1842; reread|repo|changed=False|in_repo=True=202; reread|repo|changed=None|in_repo=False=106; reread|repo|changed=None|in_repo=True=173; reread|repo|changed=True|in_repo=False=7; reread|repo|changed=True|in_repo=True=148; reread|session|changed=False|in_repo=False=240; reread|session|changed=False|in_repo=True=270; reread|session|changed=True|in_repo=False=33; reread|session|changed=True|in_repo=True=118; reread|window|changed=False|in_repo=False=1976; reread|window|changed=False|in_repo=True=2999; reread|window|changed=True|in_repo=False=41; reread|window|changed=True|in_repo=True=209

#### One-commit rule effect (old per-act rule in names/percommit/ vs new one-commit)
| file | rule | calls_with_acts | jobs | maps_opened | bash acts/checked/exists/made/missing/outside | bash missing|notfound | file acts/checked/missing | file missing|notfound | places distinct/known/unk/absent | co_use occurrences/near/linked/far | users n/p50 | repeated |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| A-twin-0 | old | 517 | 5 | 1 | 315/230/81/36/113/85 | 0 | 17/1/0 | 0 | 1/1/0/0 | 0/0/0/0 | 1/28 | 0 |
| A-twin-0 | new | 517 | 5 | 1 | 315/230/81/36/113/85 | 0 | 17/1/0 | 0 | 1/1/0/0 | 0/0/0/0 | 1/28 | 0 |
| A-twin-1 | old | 486 | 1 | 20 | 255/209/157/17/35/46 | 0 | 52/41/0 | 0 | 25/20/2/3 | 13/2/6/5 | 20/40 | 0 |
| A-twin-1 | new | 486 | 1 | 1 | 255/209/153/21/35/46 | 0 | 52/41/0 | 0 | 17/12/1/4 | 13/2/6/5 | 12/10 | 0 |
| B-kit-0 | old | 43 | 1 | 1 | 39/5/5/0/0/18 | 0 | 0/0/0 | 0 | 0/0/0/0 | 0/0/0/0 | 0/None | 0 |
| B-kit-0 | new | 43 | 1 | 1 | 39/5/5/0/0/18 | 0 | 0/0/0 | 0 | 0/0/0/0 | 0/0/0/0 | 0/None | 0 |

#### Reader (0.2): files 732, calls 79567
Count 1, token shares (catalog/packet/again/dead/own/other) and dead share per call (median/p90), calls, negative-other calls:
- all: calls 79567; 0.1486/0.0021/0.0357/0.1624/0.2978/0.3534; dead per call median 0.15 p90 0.28; negative other 130
- main: calls 34800; 0.0973/0.0004/0.027/0.1292/0.3879/0.3581; dead per call median 0.12 p90 0.18; negative other 103
- long: calls 71321; 0.1374/0.0019/0.0354/0.1622/0.3052/0.3578; dead per call median 0.15 p90 0.28; negative other 113
- under50: calls 8246; 0.4268/0.0064/0.0445/0.1655/0.1134/0.2434; dead per call median 0.14 p90 0.28; negative other 17
- helper: calls 44767; 0.2413/0.0052/0.0514/0.2222/0.1352/0.3448; dead per call median 0.2 p90 0.32; negative other 27
Count 2, working set: 551 call types; the 14 with most acts (acts; ws_tokens median/p90; share of acts at or over half the window):
- Bash:grep: 13295; 0/2044; 0.0
- Bash:sed: 9854; 290/3240; 0.0
- Bash:cat: 6163; 0/1023; 0.0
- mcp__chrome-devtools__evaluate_script: 5224; 0/0; 0.0
- Bash:python3: 5189; 61/4405; 0.0
- Read: 3549; 0/1500; 0.0
- Bash:ls: 2494; 0/179; 0.0
- Edit: 2389; 784/7081; 0.0
- Bash:git show: 2098; 0/1485; 0.0
- Bash:for: 2079; 0/1645; 0.0
- mcp__chrome-devtools__click: 2025; 0/0; 0.0
- Write: 1971; 0/0; 0.0
- Bash:npx: 1771; 50/4504; 0.0
- mcp__chrome-devtools__take_screenshot: 1400; 0/0; 0.0
  all call types: acts sum 88829; types with any act at or over half window: 0
D11 share: {"jobs": 173, "headline_short_worker_calls": 30, "short_worker_le_10_calls": {"share_of_calls_by_others": 0.998793469654505, "per_job": {"n": 173, "median": 1.0, "p90": 1.0}}, "short_worker_le_30_calls": {"share_of_calls_by_others": 0.9717973531740546, "per_job": {"n": 173, "median": 1.0, "p90": 1.0}}, "short_worker_le_100_calls": {"share_of_calls_by_others": 0.738245755149748, "per_job": {"n": 173, "median": 1.0, "p90": 1.0}}}
#### Count 6 (routing): files {"helper": 559, "main": 134}
constants: {"helper": {"F": 41763, "R": 1728932, "Wstar": 128707.5156240117, "g": 2186.1324786324785, "p_lapse": 0.010088671733622873, "sessions": 559, "with_R": 417, "with_g": 552}, "main": {"F": 40903, "R": 1739525.0, "Wstar": 133532.49247601238, "g": 2466.2545454545457, "p_lapse": 0.010887457764172466, "sessions": 173, "with_R": 74, "with_g": 95}}
totals helper: line.boundaries=20172, line.counted=4214661844, line.fresh=1094, line.meter=955910758, line.reread=7323016, real.counted=8753679127, real.meter=1206856907, stay.boundaries=20172, stay.counted=8753679127, stay.fresh=0, stay.meter=1217766591, stay.reread=0, test.boundaries=20172, test.counted=2976356633, test.fresh=4052, test.meter=967306585, test.reread=12663064
totals main: line.boundaries=14410, line.counted=3232889190, line.fresh=736, line.meter=656795697, line.reread=5027887, real.counted=15784045368, real.meter=2002408600, stay.boundaries=14410, stay.counted=15784045368, stay.fresh=0, stay.meter=1971639396, stay.reread=0, test.boundaries=14410, test.counted=2146887537, test.fresh=3145, test.meter=774824342, test.reread=9042112

### 4. Count 3 bash tallies, summed (replay `maps` tallies)

`bash:command-found` 63,215 (E-nomap 82, A-twin 867, B-kit 4,166, C-workrc 17,407, D-fomi 40,693); `bash:command-missing` 2 (all D-fomi); `bash:no-command` 2 (all D-fomi); `bash:transcript-unreadable` 0 (the key is absent in every group). The transcripts were mounted at /transcripts for every replay (the run commands used `--transcripts /transcripts`). 

### 5. The one-commit rule, measured

Old = `names/percommit/` (one commit per act), new = `names/` (one commit per transcript), same folder files. The table is the "One-commit rule effect" block in section 3. Reading it: A-twin-0 (home folder) and B-kit-0 (bookingdesk) are identical under both rules. A-twin-1 (Twin-ai folder) changed: count 4 bash: acts 255 and checked 209 and missing 35 and outside 46 unchanged; exists 157 to 153 and made 17 to 21; `missing|notfound` 0 in both; file group unchanged (52 acts, 41 checked, 0 missing). Count 5: maps opened 20 to 1, places distinct 25 to 17, known 20 to 12, unknown language 2 to 1, absent 3 to 4, users n 20 to 12 (p50 40 to 10); co-use pairs identical (13; near order 2, linked only 6, far 5; repeated 0).

### 6. What the verdict must know

- From the review (`review-0.4.md`): h is only a floor; count 4 is read as `missing|notfound`. Count 4 (`missing|notfound`) over all groups: bash 17, file 9 (D-fomi 14 + 9, C-workrc 3 + 0, others 0); of 34,299 bash and 2,824 file acts checked. The `missing|other` bucket (bash 8,941, file 292) is not counted as count 4.
- Code versions: steps started before 2026-12-04T08:09:43Z ran build `bd03bc09`, later ones `2ca29b30`; the only change is a pure code move in `maps/core.py` (into `_out_path` and `_store`), and `counts/` is unchanged. By start time (end minus seconds, from status.txt), final steps on `bd03bc09`: names-A-twin-1c-0/1 (07:35), names-C-workrc-0 (06:44), names-D-fomi-0 (07:49). Final steps on `2ca29b30`: replay-C-workrc (09:14), the whole B-kit rerun (10:25), replay-D-fomi (11:03). The 3 Dec steps (E-nomap, replay-A-twin, reader, routing) ran on the first run's code, before both; status.txt does not record its build id.
- Maps made by the prebuild helpers (v2 onward, 08:31) came from the same landed `map_at`, written first to the container's own disk (`CTREE_MAPS_DIR`), then copied into the shared cache and swapped in atomically. Maps made inside the counts steps and by prebuild v1 (1 map) were written straight to the shared folder.
- Unknowns, and why:
  - 51 fomi pairs (fomi-frontend 19, fomi-backend 32): worktree folders no longer exist, so no map; their counts 3, 4, 5 are unknown.
  - 24 harness-engineering commits (of 27): absent from the kit clone those maps are built from (checked now); names `MapUnavailable` 24 in B-kit-2, replay `map:unavailable` 26 tallies. Their counts 3, 4, 5 are unknown.
  - 4 more `MapUnavailable` (B-kit-0 1, B-kit-1 3) and the fomi 180-against-173 difference: cause not found in the files.
  - Replay: `resolve:unknown` 31,776 tallies (E-nomap 325, A-twin 274, B-kit 1,573, C-workrc 14,655, D-fomi 14,949); counted needs whose reach is unknown: 3,507 of 6,597; place is never unknown. E-nomap has no maps at all: its counts 4 and 5 are zero (0 acts checked), and in count 3 its 41 needs have reach false.
  - Count 5: places not found in their map 630 and in a language the map does not read 144 (of 1,403 distinct places over all folders); they are not in the known 629.
  - `jobs` is per folder; whether any job spans two folders is not known from the files.
  - Transcripts written after the snapshot (2026-12-03T17:40:54Z) are not in any count.
  - Counts 4 and 5 for E-nomap and replay for A-twin come from the 3 Dec run; names for A-twin were redone under the one-commit rule (A-twin-1c), the replay already used one commit per session.

DONE 2026-12-05T10:45:38Z
