# The seven measurements that run on this PC (11 December 2026)

Session 1d048803. Rows M2, M13, M17, M24 (no model calls), M25, M26, M27 (requests on the owner's account) of
`MEASUREMENTS.md`. The owner's word, which outranks the brief: "Also, yes, measure how often the last session also
fails, etc., etc., and do that measurements as well." (that is row M29; it is not one of these seven and goes to the
teammate's packet).

Programs: `kit-sandbox/scripts/v2/formula/fields/HERE/`. Outputs: `kit-sandbox/runs2/formula/fields/HERE/`.
Every figure below says how it is known: [counted] from recorded data, [measured] by a run here, [quoted] from a page
fetched on 11 December 2026.

## Part 1

### M2: how many of a job's places each test reaches [counted, no test run]

How: for each test file of the real runs of 10 December (`runs2/real/<name>/ran.jsonl`), a place is reached when the file
ran any function of the place's file ("file grain", how D187 selects) or the function of that name ("name grain", the
stricter). Then, for each job, for each test file that reaches at least one of the job's code places, the number of the
job's places it reaches. Jobs: the 57 counted large jobs (19 a codebase, `runs2/formula/large/records-*.jsonl`) and,
separately, the 900 counted changes (`runs2/<name>/records.jsonl`). Program `m2-reach-per-test.mjs`, output
`m2-reach-per-test.json`.

Limit that matters: the test runs are at one commit of each codebase (10 December). A job from another commit counts
only for the files that still exist there. So only 9 of 19 Black jobs, 13 of 19 Hono jobs and 16 of 19 Vue core jobs
have any place that a test is known to reach (38 of 57). The 57-job figures are for those.

| codebase, set (grain) | jobs with reach | test-job pairs | share of pairs reaching more than one place | places reached per test: 25th / median / 90th / largest |
|---|---|---|---|---|
| Black, 57 jobs (file) | 9 | 90 | 0.98 | 10 / 49 / 145 / 453 |
| Black, 57 jobs (name) | 9 | 64 | 0.88 | 4 / 6.5 / 25 / 129 |
| Hono, 57 jobs (file) | 13 | 648 | 0.96 | 9 / 30 / 99 / 149 |
| Hono, 57 jobs (name) | 9 | 512 | 0.92 | 3 / 4 / 14 / 29 |
| Vue core, 57 jobs (file) | 16 | 1,693 | 1.00 | 15 / 38 / 122 / 335 |
| Vue core, 57 jobs (name) | 15 | 1,105 | 0.83 | 2 / 4 / 17 / 130 |
| Black, 900 changes (file) | 216 | 1,657 | 0.74 | 1 / 3 / 11 / 209 |
| Hono, 900 changes (file) | 225 | 3,560 | 0.62 | 1 / 2 / 13 / 56 |
| Vue core, 900 changes (file) | 197 | 12,315 | 0.57 | 1 / 2 / 4 / 23 |
| Black / Hono / Vue core, 900 changes (name) | 206 / 102 / 148 | 746 / 1,206 / 3,020 | 0.67 / 0.40 / 0.26 | median 2 / 1 / 1 |

Spread across jobs (57 jobs, file grain): the median test reaches 58 to 82 % of the places of its job that any test
reaches in Black, Hono and Vue core (medians per job: 0.39, 0.97 and 0.63 of the reached places; 10th to 90th
percentile across jobs 0.04 to 1.0 in Black, 0.44 to 1.0 in Hono, 0.17 to 1.0 in Vue core).

What it says: on large jobs almost every test that reaches the job reaches several of its places (96 to 100 % at file
grain, 83 to 92 % at name grain), and the median such test reaches 30 to 49 places by file and 4 to 6.5 by name. So the
tail and the risk of F1 (a test that runs once for all the places it reaches, blame among several places) are real on
jobs of this size; on single changes they are smaller (57 to 74 % at file grain, 26 to 67 % at name grain). What the
table says it decides (F1, "2 says how much of the tail and of the risk is real"): the file-grain figure is the one the
selection uses; the name-grain figure is the lower bound.

Not shown by this count: reach by tests of the three codebases' parts that were not run (Hono's build and
non-Node runtime projects, Vue core's browser tests, Black's jupyter pass), and places whose files have moved since the
10 December commit.

### M17: seconds a copy of a working tree takes on this file system [measured]

How: `m17-copy-seconds.mjs`; five repetitions of each way, median with minimum and maximum, on C: (NTFS, a fixed disk,
1 TB; no block cloning on NTFS, the volume's own information was not readable without administrator rights, the
file system type was read with `Get-Volume`). Trees: the three codebases' working copies without `.git`, and one made-up
tree of 20,000 files of 4.9 KB (98 MB). The PC was otherwise quiet only in part (other sessions were working); the
spread shows that.

| tree | files, MB | node copy | robocopy | tar pipe | tree of hard links | git clone --local |
|---|---|---|---|---|---|---|
| Hono | 557, 5.3 | 0.83 s (0.77 to 0.94) | 0.88 (0.80 to 1.01) | 0.74 (0.64 to 1.04) | 1.04 (0.83 to 1.27) | 0.74 (0.69 to 1.01) |
| Black | 599, 6.7 | 0.86 (0.81 to 1.00) | 0.84 (0.72 to 1.06) | 0.65 (0.58 to 0.80) | 1.42 (1.00 to 1.72) | 0.96 (0.83 to 1.04) |
| Vue core | 705, 7.1 | 1.39 (1.23 to 1.55) | 1.12 (0.99 to 1.21) | 0.84 (0.73 to 0.88) | 1.71 (1.56 to 1.98) | 0.92 (0.90 to 1.10) |
| made-up | 20,000, 98 | 18.0 (16.8 to 31.1) | 14.4 (14.0 to 15.0) | 10.5 (9.8 to 14.4) | 18.6 (18.3 to 19.6) | not applicable |

(The node copy counted 46 to 48 files more in the copy than in the source for the three codebases; the other ways
had no such mismatch. Not explained; probably links followed. It does not change the times by more than a few percent.)

What it says: a tree of 560 to 700 files copies in 0.6 to 1.7 s whichever way is used; the cost is about 0.5 to 0.9 ms a
file, not per byte (20,000 files 10 to 19 s). A hard-link tree is not cheaper than a copy on this file system (a
link costs a file-system entry like a copy of a small file), so design (d) of D191 (one real tree kept for each slot,
only changed files written) is the one that saves the copy; a copy for each round or each check costs about a second
for a codebase of this size and about 10 to 20 seconds for a tree of 20,000 files. The row's own text gives no
decision; F1 D191 says the order of (b) clone, (c) overlay, (d) kept tree is "computed at set-up by a program that
tries a clone of one file": on this PC the clone is not available (NTFS), so (c) or (d).

### M24: can a request's output be read while it is produced, and can a request be cancelled [quoted]

Fetched 11 December 2026 (UTC time in `m24-docs/fetched-at.txt`) from the provider's documentation as markdown:
`streaming.md`, `cli-sdks-libraries_sdks_typescript.md`, `api_errors.md`, `api_rate-limits.md`, all in
`runs2/formula/fields/HERE/m24-docs/`.

- Output while produced: yes. Streaming page: you can "set `"stream": true` to incrementally stream the response" using
  server-sent events, in content blocks with `content_block_delta` events; thinking deltas and text deltas are separate
  event kinds (streaming page, "Event types").
- Cancelling: yes on the client side. TypeScript SDK page: "you can `break` from the loop or call
  `stream.controller.abort()`"; its error section names an `APIUserAbortError` for an aborted request.
- Whether the server stops producing, and whether tokens after the abort are counted, is not stated on the pages
  fetched. The rate-limits page says output-token limits "are evaluated in real time as output tokens are produced",
  which suggests the count follows production, but that is the page's wording for the limit, not a statement about
  cancel. This stays unknown; a run that kills a long request after its first token and reads the meter would answer
  it. Not run (it costs requests and is not one of the seven's sizes).
- The port as the teammate built it (`claude -p --output-format stream-json --include-partial-messages`, read from
  her `req3.rs` on her branch): the process writes a `stream_event` line for each delta as it is produced, and her
  program already used the first such line as the time of the first token (`begun_ms`). So the port hands over output as
  it arrives. Cancelling that port is killing the process (her run driver ends the process tree at its watchdog).
- Caution on a different path: the TypeScript page says a long non-streaming request is refused by the SDK
  (`AnthropicError`, "Long requests"); the streaming form is the one that works for long outputs.

What the table says it decides (F4 D218, with rows 1 and 2): the design "needs a request's output to be readable while
it is produced". It can be. Rows 1 and 2 of F4's list (the plan as a stream: seconds before the first entry; entries
checked one by one) are still to be measured.

### M13: whole-check failures from tests the map did not select [measured; filled in below when the runs end]

(pending)

## Part 2

(pending: needs his yes to the question that starts "approve:")
