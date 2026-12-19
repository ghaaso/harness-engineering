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

### M13: whole-check failures from tests the map did not select [measured]

How (program `m13-driver.mjs`, summary `m13-summary.mjs` -> `m13-summary.json`, one result file a change under
`runs2/formula/fields/HERE/m13/<name>/`): for each codebase, 20 past changes (first-parent commits before the commit
of the 10 December run, that change at least one non-test source file and at most 40 files), evenly spread over the
candidates. For each change C with parent P, two trees: P as committed, and S = the change's own commit with every
test file put back as at P (the change's source without the tests it was written with, so that tests which assert old
behaviour can fail). Run 1, on P with coverage: the baseline verdicts and the map (test file -> source files it
loaded, any statement run: the file grain of D187). Run 2, on S without coverage: verdicts. A failure from the change
is a test that fails on S and does not fail on P. The map selects the test files whose loaded set holds a changed file;
a failing test file the map did not select is a miss. Everything in the images of 10 December (`kitreal-*`), the
network off, per test file one process; nothing downloaded. Whole suite each time (all test files of the earlier
runs: Hono 113 files and its 4 Node-runnable projects, Vue core 196, Black 15 files, main pass only).

| codebase | changes | changes with a failure from the change | failing test files (tests) | not selected by the map |
|---|---|---|---|---|
| Hono | 20 | 2 | 2 (3 tests) | 1 file (1 test) |
| Vue core | 20 | 1 | 3 (11 tests) | 0 |
| Black | 20 | 2 | 2 (2 tests) | 0 |
| together | 60 | 5 | 7 files (16 tests) | 1 file, 1 test |

So: 7 whole-check failures in 60 changes, 1 of them (14 % of files, 6 % of tests) from a test the map did not select.
With 7 failures the interval is wide (1 of 7: about 0.4 % to 58 % at 95 %, exact binomial), so this does not test
D187's line ("more than a few of 100 whole-check failures come from tests the map did not select"): it neither meets it
nor clears it. What it does show is how one miss arises.

The one miss: a Hono change to `src/utils/url.ts` makes `runtime-tests/node/index.test.ts` fail. That test's recorded
run holds no function at all (the earlier run of 10 December recorded an empty list for it): it starts a server in
another process, and function coverage of the test process does not see what runs there. So the map has no entry for
it, and a change to any source file will not select it. This is a class (tests that run the code in a child process or
a built package), not an accident of this change; D189 keeps the whole check once at the end for this reason, and the
count says the whole check is where that failure was caught.

Coverage and limits:
- Most changes make no test fail when their tests are held at the old version (45 of the 50 usable changes): the change keeps
  behaviour the old tests check, or the old tests do not reach what it changes. A rate of failures needs more changes
  or a different way to produce failures (mutation of the change); not done.
- 7 of the 60 changes were not mapped (no test loaded any changed file: Hono 3, Vue core 3, Black 1; Black's was a
  change with no source file left to map; 6 of the 7 are among the broken-baseline changes below); a failure there would be a
  miss by construction; none was seen.
- The images hold the packages of the 10 December commit. Older commits' package files differ for a changed number of
  dependencies (recorded a change at a time as `manifestsDifferFromBase`; Hono 3 to 16 package files, Vue core 0 to 17,
  Black 0 to 1). I did not require them to be equal (that left 8 Hono candidates). A failure present on P is not
  counted. But in the oldest changes the baseline itself is broken: Vue core changes 16 to 19 had 108 test files already
  failing on P (their packages did not match) and 3 of them mapped nothing; Hono changes 14 to 19 had 21 to 22 test
  files failing on P (change 19 none run). A failure from the change inside those files cannot be told from the
  baseline, so those 4 Vue core and 6 Hono changes give no usable result: usable changes are Hono 14, Vue core 16, Black
  20 (50 in all, not 60); the failures counted above all come from usable changes.
- Black: a first attempt spread over 600 commits was dropped: before about 100 commits back its test setup fails on the
  image's pytest (a removed pytest setting), so every test file failed on both trees. The 20 Black changes are spread
  over the newest 70 candidates, and 1 test file (`test_schema`, which needs the package installed) fails on every
  tree, as on 10 December.
- Not run: the Black jupyter pass, the browser projects of Vue core, the non-Node projects of Hono. Function and file
  maps are those of V8 coverage (JavaScript) and coverage.py (Python), one process per test file.
- Machine time: 11,072 container seconds in all (Hono 1,719, Vue core 5,383, Black 3,970), the three codebases running
  at the same time, about 2 hours by the clock (12:03 to 13:59 UTC, with a pause of 13 minutes for another session's timed stages), far under the 8 hours. Median seconds
  a change (P with coverage, S without): Hono 51 and 40, Vue core 174 and 74, Black 148 and 51.

What the table says it decides: the risk of selecting tests by a map (F1 section 9 row 5): in these 60 changes the map
missed one failing file in seven, all of it a child-process test; there was no other miss where the changed files were
mapped. That points the repair at the class (tests whose code runs elsewhere get no entry, so they belong to the
always-run set of the whole check), not at the share.

## Part 2: requests on the owner's account (M25, M26, M27)

His yes: asked by me as "approve:" with the sizes, the ceiling test and the cap (my session's own tokens were 29.5 M when I asked,
the requests about 44 M, so the whole would pass 55 M); answer "Yes, cap 80 M" (11 December, about 14:15 UTC). The coordinating
session also gave its word that no session of this work was running (14:01 UTC); sessions of his other projects were idle
as far as I could see, but that is not proved: the Fable weekly meter moved 74 to 75 % while I used only Sonnet.

How a request was sent (the teammate's way, read from her `req3.rs` and `session.rs` on her branch, read only): one `claude -p`
process a request, `--output-format stream-json --verbose --include-partial-messages --no-session-persistence --model
claude-sonnet-5-5 --tools "" --strict-mcp-config --setting-sources project` and a system prompt by flag or file; this app's own CLI
binary (2.1.337, logged in to his plan); a cleared environment with only what the CLI needs; the working folder outside
every instruction file (so none of his `CLAUDE.md` is read; each request's first call wrote 620 tokens for a minimal prompt, the size
of the filler alone). Text: a seeded list of common words; nothing of his. Program `req-lab.mjs` (a closed loop that keeps W
requests in flight for 120 s, no retry of its own, halts if 10 of the last 20 end refused), analysis `req-analyse.mjs`. Every request
is a line in `runs2/formula/fields/HERE/req/*.jsonl` with its parts (start, first line, first token, end), usage in four kinds,
thinking apart, every notice with its code and every meter reading with its time; summaries in `*.summary.json`.

Not done, and why: the arm "with one sender" in place of a process a request. The CLI has no way to hold many requests in
one process, and a sender of my own would have to read his sign-in token from its file and call the API itself; I did not. So every figure
below is for a process a request. M25's five-hour window: the meter readings carried no five-hour figure (null in every stream
line and absent from the app's usage), so it is not read.

### M25: requests in flight [measured]

Sonnet 5.5, small requests (a 4.9 K-token shared part read from the cache, a one-word answer; 4,952 counted tokens a request),
each width held 120 s (the request caps were not reached), a 60 to 90 s rest between arms, burst at 4, 16, 32, 50 and one ramp
to 50 (a start every 0.4 s). 2,866 requests, 14.2 M counted tokens (14.2 M cache read), none refused: no refusal notice, no
non-"allowed" status (the stream said "allowed_warning" throughout, the plan's own warning level), no error, no request over 12 s.

| width | requests | answered | seconds a request (median, 90th) | start to the first line | first line to first token | finished a second | mean processes alive / sent and not answered |
|---|---|---|---|---|---|---|---|
| 4 | 166 | 166 | 2.0, 2.2 | 0.49 s | 1.51 s | 1.34 | 4.0 / 2.2 |
| 16 | 600 | 600 | 2.2, 2.6 | 0.72 | 1.44 | 5.11 | 16.0 / 7.8 |
| 32 | 800 | 800 | 3.2, 4.2 | 1.67 | 1.49 | 7.30 | 32.0 / 12.0 |
| 50 (burst) | 900 | 900 | 4.8, 6.7 | 3.01 | 1.66 | 7.79 | 50.0 / 14.9 |
| 50 (ramp) | 400 | 400 | 3.9, 5.8 | 2.27 | 1.58 | 7.51 | 49.2 / 14.7 |

(The held part is the steady part of each arm, from 15 s in to the last start; the ramp arm hit its 400-request cap after 54 s, so
its steady part is 35 s: it held 50 for less than the two minutes. The count of requests "sent and not answered" is the time
average of requests between their first output line and their answer, that is, already at the provider; the rest of the 50 are
still starting their process.)

What it says: all 50 were served; nothing was refused at any width. A request's time rose from 2.0 s at 4 to 4.8 s at 50, a factor
2.4 against the 1.3 that PLAN predicted (line 92). The rise is in the start of the process, which grew from 0.49 s to 3.0 s (the
machine, 50 processes of the CLI at once: 24 threads; the work is the client's), while the provider's part, from the first line to the
first token, stayed 1.4 to 1.7 s at every width (a factor 1.1) and the end of the answer came 15 to 50 ms after. So the width the
account serves is at least 50 for these requests, and the width the machine can start is lower: the completed requests a
second flatten at about 7.5 (32 in flight 7.3, 50 in flight 7.8) because of start-up, not because of the provider.
The ramp and the burst differ by less than the spread (3.9 against 4.8 s). A ceiling was not met: it is above 50 for a
small request; width above 50 was not tried (not measured: the memory 100 processes of the CLI would need on this PC).

### M26: real-size requests, cache read and not read [measured]

A shared part of 22.2 K tokens (read from the cache after its first write) plus a unique 3.8 K tail, about 770 answer tokens
(about 400 words; thinking was not used: no thinking text, two "thinking_tokens" notices only); 26.9 K counted tokens a request.

| arm | requests | held | seconds a request (median, 90th) | first line to first token | first token to the end | finished a second | counted tokens (cache read / cache write / output) |
|---|---|---|---|---|---|---|---|
| 50 in flight, shared part read | 498 | 120 s (131 s with the last answers) | 11.7, 14.1 | 1.63 s | 8.25 s | 3.81 | 13.4 M (11.07 / 1.94 / 0.38) |
| 16 in flight, shared part changed each request (not read) | 176 | 120 s (130 s) | 10.8, 11.7 | 1.65 | 8.23 | 1.36 | 4.73 M (0 / 4.60 / 0.13) |

None refused (the one line the first run flagged was a "thinking_tokens" notice, not a refusal). At 50 in flight 33 requests were on
average generating at once (between the first token and the end), at 16, 11.6. The time to write the answer was the same at 50
(8.25 s for 768 tokens, 10.7 ms a token) as at 16 (8.23 s): the provider did not slow as more were in flight, at a cache hit or without. With the shared part
not read, a request did not take longer (first line to first token 1.65 against 1.63 s) and was not refused at 16; at 50
without the cache the test was not run (the brief asked for 16 there). So D232's "refuses a cold cache at a width well under
the ceiling" is neither met nor refuted at 16: the ceiling for cold requests is above 16 on this plan.
Counted sizes are smaller than the file's 25 M and 8 M because the arms are time-bound (120 s): requests took 11.7 s, not the 7 s
the file's 900 requests imply, and 498 at 50 and 176 at 16 is what 120 s held gave.

### M27: the plan's window and the weight of each kind of token [measured; only bounds]

The meter is the weekly "all models" percentage, read as a whole number by the app and as hundredths in each stream line (which
gave 0.60 at the first request and 0.63 at the end, a rise of 3 points; the app read 61 at 14:18 and 63 at 14:38: 2 points).
All the requests of part 2 (3,544, including 4 calibration requests): 32.4 M counted tokens, of which cache read 25.27 M,
cache write 6.57 M, fresh input 7 thousand, output 0.53 M. The Fable weekly meter moved too (74 to 75) without a Fable request from me:
use by something else on the account is not excluded, and the plan's weekly meter has a resolution of one point.

| arm | counted (cache read / write / output) | weekly meter before, after (app / stream) |
|---|---|---|
| M25, 5 arms | 14.2 M (14.2 / 0 / 0.01) | 61, 62 / 0.60, 0.61 |
| M26 cached at 50 | 13.4 M (11.07 / 1.94 / 0.38) | 62, 62 / 0.61, 0.62 |
| M26 not read at 16 | 4.73 M (0 / 4.60 / 0.13) | 62, 63 / 0.62, 0.63 |

What it says: 100 % of the week is more than about 1 billion counted tokens if every kind weighs the same (32.4 M for 2 to 3 points:
1.1 to 1.6 B), and the cache-read-only arm (14.2 M, one point) says a point is about 14 M cache-read tokens at most, 14 M
being an upper bound by the resolution (the real rise was between 0 and 2 points). The weights of cache write against cache
read against output are not told apart: each arm moved the meter by 0 or 1 point. To weigh them, one kind alone has to move the
meter by about 5 points, which is roughly 50 to 100 M tokens of one kind at these weights, more than this test's size ("the workload of 1
serves" did not serve: 1 is itself under the meter's resolution). The five-hour window did not show at all. The row is answered as a
bound and a statement of what is missing, not as a number.

What the table says these rows decide: whether 50 lanes are 50 (yes at the provider: nothing refused, generation time flat
from 16 to 50; the machine's process start is the limit and it costs a factor 2.4 in a small request's time at 50), and the
ceiling under the owner's plan (above 50 in flight for these requests; the window of the plan not resolved to a size, only to
more than about 1 B counted tokens for the week at equal weight).

## Limits

One account (Ultra plan), one day, Sonnet 5.5 only, a process a request, widths up to 50, shared with whatever else ran
on the account that day (not excluded). The M13 changes are 50 usable of 60 and the failures are 7. M2 rests on the reach
of one commit's test runs.

## Tokens

My own session 36.8 M by `sum-session.mjs` at 14:37 UTC (long waits re-read a large window), the requests 32.4 M counted (not
in that sum): about 69 M together against the cap of 80 M the owner set (55 M in the brief).

DONE
