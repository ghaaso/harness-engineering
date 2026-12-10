# Lists (b), all files

## S1

### (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| one-file jobs among the owner's past jobs | 191 of 564 (33.9 %), 13.9 % of the hours | `units/kit-speed/MEASUREMENTS.md` line 437 [opened] |
| files per job | median 3, mean 7 | same, line 409 [opened] |
| files written once; by more than one thread | 78.6 %; 1.7 % | same, line 436 [opened] |
| largest piece of a job | 2.1 times the mean piece (median); 28 % of the work after the front (median), 21 % pooled | same, line 436 [opened] |
| commands over 60 s; a thread waiting alone on one | 21.6 % of work time; 15.8 % | same, line 434 [opened] |
| write turns; whole-file writes among them | 16.4 % of work time; 62 % | same, line 270 [opened] |
| a helper's time to its first write; launch | median 209 s (13 turns); 3.8 s | same, line 214 [opened]; C50-24 [account] |
| never counted on past jobs | which pieces were independent; read and write sets; the true span; start cost apart from own work | C50-24 [account] |
| turns of an agent on one issue | "upwards of 30 or 40" | P50-34 [account] |
| text shown per stage of a staged locator | 3,424, 698, about 190 lines | `agentless/paper.txt` 810-838 [opened] |
| default budget of a repository map | 1k tokens | P52-108 [account] |
| largest program sliced by the summary method | 51,000 lines of C | P50-14, P51-25 [account] |
| regrouping commits: window; size dropped as a merge | 200 s; more than 30 entities | P51-2 [account] |
| co-change query; all rules beforehand | about 0.5 s; several days | P51-6 [account] |
| batch test train | every 3 h; 1,000 sampled tests a change; union run over 6 h | `ch22.txt` 137-146 [opened] |
| edits above which a generating tool beats hands | about 500 | P51-68 [account] |
| bound on passes of a fixed-point loop in a spreadsheet | 100 by default | P49-55 [account] |
| a hash against a key in a build trace | 32 bytes against 4 | P49-41 [account] |
| cost of one thread start; chosen beat | 1.2 to 1.9 µs; 30 µs | P51-34 [account] |
| hand-parallelised reference set | 13 programs, 50,000 lines | `L9.txt` 484-486 [opened] |
| the conflict study's base | 9 projects, 3.4 M lines, 550,000 versions; tool of 5,200 lines | P49-17, P49-28 [account] |
| tables of other tools' and models' scores | not transcribed by the readers or here (CLAUDE.md rule 9) | P50-34 to P50-42, P51-40 |


## S2

## (b) Plain facts and limits that are not mechanisms

All [account] unless marked. A default is a configured value, not a measurement.

| fact | value | place |
|---|---|---|
| fixed overhead of a grid job; least job length advised | 60 s or more; 10 minutes | X-243 lines 26-33 |
| overhead of the manager per task | HyperQueue about 0.1 ms [opened]; Dask about 1 ms [opened]; Parsl 3.47, 6.87, 9.83 ms by executor [opened], two other systems 11.72 and 16.19 ms | `hyperqueue\faq.md` 49; `dask-futures\text.txt` 72; `parsl\text.txt` 206 |
| throughput of one scheduler | Flux depth 1: 10 jobs/s [opened]; central schedulers "capped at tens of jobs/sec"; a system on a database 4 tasks/s; AiiDA about 35,000 processes an hour | `flux\text.txt` 145; old account A8, A7; X-237 line 615 |
| largest counts of workers on one manager | Parsl 65,536 on 2,048 nodes and 262,144 on 8,192 (bounded by the allocation); a central-scheduler system 8,192; a database system 1,024; Work Queue's status example 4,873 | old account A7, A2 |
| connections a database allows | 100 by default, which bounds AiiDA's workers | old account A9 |
| a machine's own launcher | 1,000 concurrent applications per batch job, about 100 in effect for short tasks; 8 units a node by ssh; one launch process per task fails above 16,000 | old account A5 |
| a machine of 1.6 million cores | failures at about 1,500 small jobs at once; 3 to 5 thousand after tuning | old account A8 |
| HTCondor per remote resource | 10 job managers; 1,000 submitted jobs (as of 8.3.5) | X-243 1306-1339 |
| cap on results collected at Spark's driver | 1 g; the job is aborted above it | X-261 220-230 |
| bounded queues | Spark listener 10,000 events (dropped when full); epoch backlog 10,000 (the stream stops) | X-261 2659-2713, 5006-5010 |
| pool of connections of a Dask client | 512 | X-241 800-872 |
| files listed in a Snakemake job script | at most 100, else none | X-246 1421 |
| nesting of Snakemake input functions | 10 | X-246 96-97 |
| bounds of a Nextflow agent | 20 iterations; 120 s a request; 32 KB of tool output inline; 1 h for its connection; skills 64 files or 256 KB in the key | X-245 ag:381-413, 490 |
| Ray's control store | stalled at 50 million tracked tasks without flushing | old account A13 |
| idle time before a worker leaves | Work Queue and TaskVine workers 15 minutes; their factory 300 s; HyperQueue 5 minutes; Spark executor 60 s | old account A1, A2, A3; X-261 3093-3213 |
| heartbeats and time-outs | Spark 10 s and 120 s; TaskVine 300 s and 30 s; AiiDA two missed in a row [opened], interval not given; Spark Connect 60 s and 20 s | X-261 2184-2199, 3250-3409; old account A1; `aiida-engine\text.txt` 912-914 |
| waits | Spark locality 3 s; backlog before more executors 1 s; forced garbage collection 30 minutes; exclusion of a failing executor 1 h | X-261 2588-2621, 3093-3213, 2090-2130, 2759-2871 |
| counts of retries by default | Spark task 4 in a row, stage 4, flow 2; HyperQueue crashes 5 [opened]; WDL, Dask, Parsl 0; TaskVine without limit | X-261 2983-3049, 4675-4679; `hyperqueue\jobs_jobs.md` 431-436; X-257 6163-6167; old account |
| speculation defaults in Spark | off; multiplier 3; fraction 0.9; interval 100 ms; least run time 100 ms | X-261 2873-2956 |
| Cromwell's example settings | cached results older than 90 days filtered; block lists live 1 to 2 hours | old account A15 |
| checksum in place of a time stamp in Snakemake | for inputs up to 1 MB | X-246 1326-1328 |
| building Snakemake's graph | 0.2 s and 2.88 MB for 11 jobs; 60 s and 1.1 GB for 90,000 | X-247 1170-1171 |
| Colmena's delays | launch 1,015 ms; interpreter start 100 s; inference worker ready after a median 3 minutes | X-238 246, 281-283, 324 |
| DeepDriveMD's overhead in the staged form | 254 to 376 s a run, 310 s on average | X-239 327-353 |
| Decima | under 15 ms a decision; about 5 s a training iteration | X-248 842-843 |
| Toil's run | 19,952 samples; about 32,000 cores; 90 h; 368,000 jobs; 1.30 dollars a sample; 2.5-fold cheaper on machines that can be taken away, with over 2,000 terminations | X-258 408-482 |
| Ray, resources declared per task | cost down 4.5 times; 18 times with machines that can be taken away | old account A13 |
| variability of shared cloud machines | response times by factors of 4 and 2; network 1.7; I/O 2.7 | X-250 L626 |
| AiiDA's record store | 7,318,371 nodes; a JSON column 25 times smaller than the attribute table and 1.5 times smaller than the raw files; one query 75 times faster in total; stored reachability 226 million rows and 200 GB for one million nodes, on demand about twice as slow | X-237 487-531 |
| Pegasus in use | about 1.5 million workflows and 1.2 billion jobs since January 2013 | X-254 348-353 |
| one study of CyberShake, as printed | the text: 1,144 locations, 739 hours, about 22,000 jobs; its Table 1: 1,132 sites, 716 hours, 21,912 jobs (they differ as printed) | X-253 1031-1045, 1087-1109 |
| Galaxy's main server (2018) | 245,000 jobs a month by 20,000 users | X-259 L354 |
| releases | Pegasus about every 9 months; Galaxy every four months | X-254 281-283; X-259 L360 |
| growth of genomic data | doubling every nine months | X-250 L86 |

**Gaps in the texts themselves** (for the join's list of what was never read): X-244 (the Pegasus reliability page)
is a saved "Page not found" and holds nothing. X-254 lacks printed page 5 (sections 4.1 and 4.2 and the start of 4.3,
on clustering). X-249's Table 1 lost its marks, so which system has which feature cannot be read. Of X-248 only
section 7 is in the accounts (sections 1 to 6, 8 and the appendices are not). Of X-246, lines 1837 to 2206 (the
checkpoint section, rule inheritance, MPI support and others) were read in an earlier round and are not in these
accounts. Toil's supplementary notes, which hold its design, are not on disk. The formula of Spark's back-pressure
controller and the capacity formulas of Work Queue and TaskVine are not in the texts read. O2-15's bar labels and
O2-50's panel order are as the extraction gives them and were not opened.


## S3a

## (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| tokens of one coding run, one agent holding two requirements (Opus 4.8, contradictory family; thousands) | fresh 1.4; written to cache 37.7; read from cache 854.8; output 14.6; effective 197.6 | X-273 table 18, l.2223-2263 [opened; read by order, each row checked against the cost formula] |
| the same, complementary family | 0.1; 72.4; 2,525.4; 26.7; 458.4 | the same table |
| the same, orchestrator with two sub-agents (contradictory) | 1.7; 84.1; 980.2; 25.6; 312.0 | the same table |
| the same, two agents side by side, unaware | 2.3; 50.5; 966.2; 16.4; 231.6 | the same table |
| the same, in turn AB; ABAB | 2.4; 51.1; 969.0; 16.6; 233.3 and 4.8; 83.6; 1,506.4; 26.6; 372.0 | the same table |
| the weights of that study's one cost number | input 1, cache-write 1, cache-read 0.1, output 5 | parallact l.185 [opened] |
| the harness of those runs | Claude Code 2.1.269, Opus 4.8, high effort, 1M window | X-273 l.2817 [opened]; A8-066 |
| a receive that waits | up to 90 s | X-273 l.2898 [opened] |
| cost against writers allowed (2, 4, 8), shared workspace | $199, $292, $429; elapsed time about constant (13 h over 16 repositories) | storm l.445 [opened] |
| the hold given to a refused writer | up to 30 s | storm l.200 [opened] |
| one run of a self-improving search | about USD 22,000, about 2 weeks; 60 tasks cost $350 or $5 by model | P45-26 |
| one run of the simpler design search | $300 to $500 | P46-1, P46-8 |
| a model judge over traces | $1.8 a trace on average; traces of over 15,000 lines | P45-3, P45-1 |
| one build of a 22-role system | 400 to 500 and more agent calls | P48-1 |
| planner and final answer in an eight-way question | 1.88 s and 1.62 s; a search 0.61 s on average, the slowest 1.13 s | O3-23 |
| tools' share of an agent's end-to-end time | 45 to 57 % | P46-27 |
| a pattern predictor's overhead | under 100 ms | P46-33 |
| a guess against a person typing | 2 to 3 s against about 30 s | P46-23 |
| chance that all of k servers are busy (load A, servers k, chance) | (20, 30, 0.025), (100, 117, 0.064), (500, 527, 0.158), (1000, 1029, 0.262) | Q1-27 |
| states of 49 stations with 24 states each | 24^49 | Q1-11 |


## S3b

### (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| memory needs by kind of job in the first genome system | 2 GB (application master), 4 GB (join), 6 GB, 10 GB, 16 GB, 32 GB | AR1-2, `S/HalvadeResourceManager.java` 35 to 50 |
| the documentation's node | 128 GB, 24 cores (48 threads) | AR1-2, `D/hadoop.rst` 146 to 173 |
| second phase held until this share of the first is done | 0.99 | `S/HalvadeResourceManager.java` 118 [opened] |
| share of a container given to the task's own process | 40 % (80 % in the joining job) | same, 111 to 115 [opened] |
| task time limit set in the documentation | 30 minutes | AR1-12, `D/hadoop.rst` 136 to 143 |
| size of an input part; of a block | 60,000,000 bytes; 50,000 lines | AR1-10 |
| default reference size and item length | 3,088,286,401; 151 | AR1-10 |
| poll of a node's lock; buffer of the check | 1,000 ms; 512 MB | AR1-13 |
| constants declared and used nowhere | `RETRIES = 3`; `MIN_THRESHOLD = 1.25`; `REDUCE_TASKS_FACTOR = 1.68 * 15` | AR1-12, AR1-4, AR1-3 |
| scaling test of the second genome system | 1 to 32 executors, 32 threads and 200 GB each | `Doc/benchmarks/algorithms.rst` 9 to 14 [opened] |
| its comparison with another toolkit (not a reason for any form, rule 9) | 1.4 and 1.1 times on two stages | AR1-28 |
| its storage against three other formats | 20 % smaller; 43 % for a reference-compressed one; text about 10 % smaller for one kind | AR1-28 |
| workflow engine: workers; slots per worker; recursion limit | 1; 200; 3,000 | AR2-1, AR2-3 |
| its poll interval for a waiting parent | 60 s (0.0 on a test profile) | AR2-1, AR2-15 |
| its task message lifetime; reply lifetimes; fetch and task time limits | 7 days; 66 s and 60 s; 5.0 s and 10 s | AR2-3 |
| heartbeats of its two brokers | 600 s; 2.0 s with a timeout of 6.0 s | AR2-3, AR2-6 |
| its retry of a remote operation | first wait 20 s, 5 attempts (function defaults 10.0 s, 5) | AR2-11; `engine/utils.py` 243 to 244 [opened] |
| wait before a remote connection is opened; least polling interval | 15.0 s (0.0 local); 10.0 s | AR2-12, AR2-13 |
| cap of the restart wrapper; its exit codes | 5; 301, 302, 401, 402 | AR2-17 |
| exit codes that bar a result from reuse | 100, 110, 120, 131, 140, 150, 160 | AR2-19 |
| reuse by default | off | AR2-20 |
| first agent system: step cap; recorded runs | 10; 184, 235 and 228 runs of 42 messages | AR3-1, AR3-4 |
| its closed lists | 12, 8 and 4 options; 4, 30 and 3 | AR3-4 |
| its graded attempts (7 targets, 5 attempts, 7 models) | grades 1 to 5: 61, 36, 41, 29, 70; 7 blank | AR3-8 |
| its justifications sorted into kinds | 113 rows, 8 kinds; "All options are suitable" alone in 17 | AR3-7 |
| second agent system: rounds, batch, pool | 6 and 32 by default (5 and 128 as run); 18,939 | AR3-9 |
| its size past which results are summarised; its tries to fill a batch | 1,500 rows; 20 | AR3-11, AR3-12 |
| its wait on a refused outside request | 10 s, repeated without limit | AR3-15 |
| third agent system: step limits; time limit; cap on returned text | 500 (50 in the older form); 600 s; 10,000 characters | AR3-24, AR3-33, AR3-26 |
| its stock of tools; tries for a parsable tool description | 22 modules, about 224 entries (a count by pattern); 7 | AR3-27, AR3-29 |
| its reading chunks | 4,000 characters, 400 of overlap | AR3-34 |
| the meeting library's two temperatures | 0.2 and 0.8 | AR4-7 |
| its price table, dated 30 December 2025 in the code | output priced at 8 times input for each of the three models the account quotes (14 / 1.75, 168 / 21, 0.4 / 0.05) [mine] | AR4-9, `constants.py` 5 to 30 |
| its search tool | 3 sources by default; twice that asked for | AR4-8 |
| literature system: run time limit; step cap | 500 s; none by default | AR5-4, AR5-3 |
| its retrieval and answer settings | 8 a page; 10 chunks; 4 calls at once; top 1 shown to the agent; 5 sources; cutoff 1; chunks of 5,000 characters, 250 of overlap | AR5-7, AR5-8, AR5-11 |
| its index build | 5 files at once; commit every file; 1,000 tries for the lock, waits up to 60 s; warning above 999 files; page limit 1,280,000 characters | AR5-14 |
| its metadata lookups | time limit 10.0 s; 10 at once in bulk | AR5-17 |
| agent framework: idle environments closed after; client time limit | 3,600 s; 300.0 s | AR5-25 |
| its code-running environment | 300.0 s a call, 600 a cell; 3,000 characters returned | AR5-32 |
| its worths of the three outcomes; default grading model | 1.0, 0.1, -1.0; a small model at temperature 0 | AR5-28, AR5-27 |


## S4a

## (b) Plain facts and limits that are not mechanisms

All read, none exercised. H = `hooks.md`; the other files are in the folder E of the head.

| fact | value | place |
|---|---|---|
| hook events; of them stoppable by exit code 2 | 34; 17 | H:33-66, 1038-1071 (rows counted by program) |
| events by handler kinds | 12 take all five; 1 takes four; 19 take command, http, mcp_tool; Setup command only; SessionStart command and mcp_tool | H:4080-4119 |
| default timeout of a command, http or mcp_tool hook | 600 s; 30 s before a prompt and around a model switch; 10 s on MessageDisplay | H:427 |
| default timeout of a prompt hook; of an agent hook | 30 s; 60 s (the guide adds "or 30 on `UserPromptSubmit`"; the reference does not) | H:427, 4159, 4237; `hooks-guide.md`:957-958 |
| all SessionEnd hooks together | 1.5 s; raised to the longest per-hook timeout in settings, at most 60 s | H:3789-3791 |
| prompt or agent hooks running at once on one event | 12, the rest wait | H:411 |
| turns of an agent hook's subagent | up to 50 | H:4230 |
| refusals of a finish in a row before the host overrides | 8, counted anew after each tool call; `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` raises it | H:2945; `hooks-guide.md`:1024 [account] |
| times a subagent is told its hand-back was refused | up to 3 | H:2144 |
| text a hook puts before the model | 10,000 characters a string; over it a file path and the first 2,000; no setting raises it | H:1098-1102 |
| a hook's note to the auto-mode classifier | 2,000 characters a tool call, shared by all hooks | H:2460 [account] |
| frontmatter hooks of one source of skills in a session | 1,024 hooks; 16,384 matcher characters | H:716 [account] |
| a non-async hook whose child keeps its output open | up to 10 s more | H:919 |
| hooks on a result after the turn was ended | 10 s | H:2365-2369 [account] |
| a late PostModelSwitch output | waits 5 s, then goes with the request after | H:3755 |
| files listed for a shell command | 200 paths; diffs of 5 files | H:1934-1935 [account] |
| entries of work in flight given to a finish hook | each text cut at 1,000 characters | H:2958-2972 [account] |
| questions in one AskUserQuestion call | 1 to 4 | H:2066 [account] |
| a deferred session kept on disk | `cleanupPeriodDays`, 30 days by default; no limit on resumes | H:2215 |
| a cache entry's life | 5 minutes after its last use; 1 hour with `subagentPromptCacheTtl` = `1h`; a main conversation reports `"5m"` or `"1h"` | `plugins_mods_api.md`:156; H:3645 |
| cache breakpoints in one request | 4 | `plugins_mods_api.md`:157 |
| the page's case of a resume or a model switch | 182,340 tokens sent again after 90 minutes (the page prices the write in dollars; this repository reports tokens) | H:1343-1346, 3661-3664 |
| `$.model.complete` output | 1,024 tokens by default; up to 64,000 or the model's limit | `plugins_mods_reference.md`:192 |
| a mod hook's own time for one event; a catch handler | 10 s (50 ms for `prompt.edit`); 1 s | :185-187 |
| a process a mod runs | 30 s by default, 10 minutes at most; 4 MiB each of stdout and stderr | :190-191 |
| a file read or written by a mod; an HTTP body; the store | 4 MiB; 4 MiB, 30 s, 5 redirects; 4 MiB of JSON in all | :193-197, 213 |
| transcript entries a mod can read | the newest 4,096 | :214 |
| a drop or deny reason | 4,096 characters | :198 |
| redraws; a toast; placed rows | 10 a second, 30 in the terminal; 4 s; 500 a mod | :216, 222, 224 |
| names of commands, tools, subagent types | letters, digits, `_`, `-`, up to 64 characters | :229 |
| one off-line test | 5 s unless set | :230 |
| the platform's notices to a waiting person | a permission prompt after about 6 s; idle after about 60 s; sleep over about 30 minutes; a reset more than 24 hours away | `hooks-guide.md`:184-196 [account] |
| the always-loaded instruction file | "under 200 lines" | `features-overview.md`:110 [account] |
| a language server's messages; an unanswered request | headers 64 KiB, bodies 32 MiB; fails after 60 s | `plugins_components.md`:457; `plugins_manifest-reference.md`:339 [account] |
| cached files of a removed plugin | kept 14 days | `plugins_security.md`:112 [account] |
| version floors the mechanisms above lean on | mods v2.1.287; blocks for cache breakpoints v2.1.292; `onFailure` v2.1.295 (v2.1.328 for mcp_tool); `Hooks:` duration lines v2.1.296; a mod's prompts refused at the turn cap v2.1.299, subagent turns counted v2.1.304; the model-switch events and the resume cost fields v2.1.251; `SubagentHandback` v2.1.271; `breakPromptCache` v2.1.321; `PreSkillShellCommand` v2.1.332 | at the entries named in the mechanisms |


## S4b

## (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| subagents running at once in one session | 20 by default; settable to any positive whole number; ultracode exempt; resumes and `/subtask` forks pass it | `sub-agents.md` lines 1113 to 1118 [opened] |
| total subagents over a session | no limit | `sub-agents.md` line 1122 [opened] |
| layers of subagents below the main conversation | 3 by default; settable; `1` turns nesting off | `sub-agents.md` lines 1088 to 1105 [opened] |
| a fork | cannot spawn a fork; runs on the parent's model | `sub-agents.md` lines 1298, 1303 [opened] |
| fork mode on by default | from v2.1.302 (interactive terminal from v2.1.232) | `sub-agents.md` line 1312 [opened] |
| descriptions of all custom subagents | a warning above 15,000 tokens; all still load | O7c-46, O7c-70 |
| skills preloaded into a subagent | the first 32 names | O7c-65 |
| a subagent's name | at most 256 characters | O7c-54 |
| a subagent's own compaction window | at least 100,000 tokens | `sub-agents.md` line 305 [opened] |
| effort levels | low, medium, high, xhigh, max; by model | `sub-agents.md` line 312 [opened] |
| a memory index loaded at a start | the first 200 lines or 25 KB | O7c-4, O7c-66 |
| CLAUDE.md, the page's aim | under 200 lines | `costs.md` line 345 [opened] |
| project instructions | up to 16,000 characters | O7c-32 |
| project uploads | 1,000 files and 2 GB at a time; one file up to 480 MB; 10 folders | O7c-35 |
| a loop's default prompt file | cut at 25,000 bytes | O7b-5 |
| scheduled tasks in one session | 50; ids of 8 characters | O7b-8 |
| shortest schedule | 1 minute in a session; 1 hour in the cloud | O7b-1 |
| the scheduler's check | every second; fires between turns only | `scheduled-tasks.md` line 178 [opened] |
| a recurring task's life | 30 days (7 before v2.1.330) | `scheduled-tasks.md` line 213 [opened] |
| a self-paced loop's wait | 1 minute to 1 hour; the loop ends after 30 days | O7b-4 |
| shift of a scheduled run | late by up to half the gap, 30 minutes at most; a one-shot on the hour or half hour up to 90 seconds early; every five minutes: 4 m 45 s after the last | `scheduled-tasks.md` lines 190 to 209 [opened] |
| the cache's life | 5 minutes or 1 hour; main conversation 1 hour on a subscription inside included usage, else 5 minutes; everything else 5 minutes; both settable | `prompt-caching.md` lines 271 to 301 [opened] |
| breakpoints on one request | 4 | `api.md` line 153 [opened] |
| what shares a cache | same organisation, model, speed and prefix; in Claude Code in effect one machine and one directory | `prompt-caching.md` lines 315 to 320 [opened] |
| thinking | billed as output; "tens of thousands of tokens per request" by default; cannot be turned off on Opus 5.5, Sonnet 5.5, Haiku 5.5 and Fable | `costs.md` lines 349 to 351 [opened] |
| an agent team in plan mode | about 7 times a standard session's tokens | `costs.md` line 363 [opened] |
| the plan's allowance | a rolling five-hour window and a weekly window; shared by all models and with the chat products; model-family limits beside it | O7d-24; `costs.md` line 235 [opened] |
| at the plan's limit | a thread waits and continues at the reset by default; the work counts against the next window | `claude-projects.md` line 499 [opened] |
| API organisations, recommended rate per user | 200k to 300k tokens a minute (1 to 5 users) down to 10k to 15k (500 and more); 5 to 7 requests a minute down to 0.25 to 0.35 | O7d-25 |
| goal check-ins while idle | at most 3 per goal between prompts | `costs.md` line 393 [opened] |
| the usage page | rows for behaviours at 10 % or more of recent use; windows of 24 hours or 7 days; local history only | `costs.md` lines 63 to 70 [opened] |
| last-known plan reading | shown if loaded within 60 minutes; the endpoint is rate limited | O7d-21 |
| the session cost figure | list price times tokens, computed locally; times 1.1 for data-residency responses; counts toward the spend cap | `costs.md` lines 25, 38 [opened] |
| dollars per developer (enterprise deployments) | about 13 a day on average, 150 to 250 a month, under 30 a day for 90 % | O7d-16 |
| a row's status text | at most once every 15 seconds, no request; a summary by a small model at each turn's end | O7b-22 |
| an idle session's process | stopped after about an hour unattached; the conversation stays on disk | `agent-view.md` line 852 [opened] |
| sessions without a supervisor | stop after about a minute (macOS, Linux) | `agent-view.md` line 855 [opened] |
| after a shutdown | failed if last progress within 48 hours, stopped if older | O7b-52 |
| a shell job's output | in memory only; gone about 5 minutes after exit | O7b-37 |
| moving a session to the background | waits about 10 seconds for a running tool | O7b-26 |
| transcripts kept | 30 days by default | O7c-81 |
| a headless run's wait for background work | 10 minutes of idle waiting, then partial results dropped; a monitor's watch 5 minutes | `headless.md` lines 79 to 85 [opened] |
| a headless run, other limits | piped input 10 MB; MCP wait 30 seconds; stream drain 30 seconds; exit code 143 on a terminate signal | O7d-45, O7d-51, O7d-47, O7d-43 |
| bare mode | no subscription login: an API key or a helper | `headless.md` lines 43, 49 [opened] |
| headless runs with no mode set | start in Manual mode from v2.1.302 | O7d-52 |
| a mod's calls | a process 30 seconds by default; 5 redirects; a wasm file up to 64 MiB | `api.md` lines 426 to 433 [opened] |
| messages between sessions | about a million characters; 50 queued; 100 held; a default hold lapses after 5 minutes; an idle-notice subscription after 12 hours; an inbox line within 30 seconds | O7d-78, O7d-79, O7d-80; `cross-session-messaging.md` line 100 [opened] |
| a container and its host | sessions cannot message each other; nor WSL 2 and native Windows on one computer | O7d-76 |
| a new worktree's base | the remote default branch, fetched if older than 24 hours with a 5-second cap; or the local head | O7d-65 |
| a thread on the user's own computer | needs v2.1.302; does not load the project's memory files | O7c-31 |
| a project's thread | marked resolved by itself after a week without activity | O7c-26 |
| Projects | not in the terminal program, the editor extensions or the cloud providers | O7c-43 |


## S5a

## (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| ceiling of one database node handing out jobs | 5 to 6.5 a second (300 to 400 a minute); packing adds about 20 % | fireworks-2015 lines 685 to 687 [opened] |
| typical use of that system | jobs of 600 to 360,000 s, 50 to about 2,000 at once | fireworks-2015 lines 696 to 700 [opened] |
| heartbeat; a run is lost after | 3,600 s; 4 x 3,600 s | `fw_config.py` lines 52, 53 [opened by search] |
| a reserved job not started is released after | 14 days | `fw_config.py` line 57 [opened by search] |
| wait for a workflow's lock; a worker's sleep when nothing is ready | 300 s; 60 s | `fw_config.py` lines 60, 63 [opened by search] |
| failure rate of the codes that system runs with standard settings | about 10 % | A6-054 [account] |
| screening platform: wait before taking the list; a loser's sleep; a silent holder is dead after | 3 to 10 s; 10 to 30 s; 300 s | `all.ctrl` lines 134, 136; `prepare-todolists.sh` lines 331 to 362 [opened by search] |
| screening platform: the list's pieces; items a queue; items a refilling step | 10,000 collections; 100,000; 10,000 | `all.ctrl` lines 97, 105, 110 [opened by search] |
| screening platform: wall time; steps a job; queues a step; no new collection under | 7 days; 1; 8; 10 minutes left | `all.ctrl` lines 19, 27, 39, 127 [opened by search] |
| screening platform: time an item; one processor for a billion items; 10,000 processors | about 5 s at the fastest setting, 15 s on average; 475 years; about two weeks | virtualflow-2020 lines 24, 69 [opened] |
| volunteer client: pause between receivers; wait after the n-th failure; limits | 5 s; 2^min(9, n) s; under 10, none while asking for work, 50 for handing in | `Unit.cpp` lines 78, 1036 to 1038 [opened by search] |
| volunteer client: a unit is stalled after | ten reporting intervals, at least 10 minutes, at most 1 hour | A6-098 [account] |
| volunteer project, February 2009 | about 400,000 machines, 70 work servers, over 350 terabytes | A5-052 [account] |
| the volunteer unit of work | about 100 K of transfer, hours to days of computing | foldingathome-genomeathome lines 151 to 153 [opened] |
| workflow engine: tries; first wait and factor; wait to see a result; missing checks | 2; 2 s and 3; 30 s; the third | A6-077, A6-079, A6-080 [account; defaults not opened] |
| workflow engine, the large run | 32,000 cores, 90 hours, 368,000 jobs, $1.30 a sample, over 2,000 terminations | toil-2017 lines 283 to 285, 323 to 325 [opened] |
| balanced regions: margin; processor use | 3 kilobases; 92 % against 46 % and 30 % | churchill-2015 lines 72, 25 [opened] |
| map, sort, reduce: piece sizes; preparation of the input | about 60 MB and 2.5 million letters; about 1.5 hours | halvade-2015 lines 70, 88 [opened] |
| cluster engine: splits of one genome's file at 128 MB; most tasks of one input | 500 to 1,500; 935 | nothaft-thesis-2017 lines 1155 to 1156, 3076 [opened] |
| cluster engine: differing bases against the standard tool | 5,000 of 180 billion | nothaft-sigmod-2015 lines 388 to 389 [opened] |
| short runs: what 100 graphics processors give | 10 microseconds a day in total, a millisecond in three months | msm-schwantes-2014 lines 297 to 300 [opened] |
| hypothesis system: rating of a new item | 1200 | ai-co-scientist line 949 [opened] |
| world-model system: tasks a cycle; cycles; hours; data | up to 10; up to 20; up to 12; about 5 GB | ai-kosmos lines 15, 24, 88, 1005 [opened] |
| judged ranking: comparisons above 25 items; the judge repeats itself; people | 300; 88 %; 61 % | A4-014, A4-015 [account; not opened] |
| tree search: the set that counts as available; an example plan | 423,731 items; six steps in 5.4 s | plan-segler-mcts lines 283, 290 [opened] |
| best-first planner: budget; a call; ways returned per call | 500 calls; about 0.3 s; 50 | plan-retro-star lines 358, 393; O4-1 [opened; account] |
| planning suite: nodes a search; plans returned | 5,000; 200 | plan-askcos lines 497, 432 [opened] |
| agent tree: depth; one session's tokens, time and price; the model's window | 6; 3,250,167, 2,878 s, 9.805 USD; 200 K | ai-el-agente lines 473, 2409, 479 [opened] |
| agent tree: cores a job on a 48-core machine | 16 asked; 4 to 24 advised | P06-5 [account] |
| literature agent: a text chunk; its summary; chunks ranked; summaries in the answer | 2,250 tokens; 200 to 400; 30 (25); 15 (5) | ai-paperqa2 lines 724 to 725 [opened]; P11-3, P11-4 [account] |
| literature agent: candidates a search; link step: score, fraction, cap | 12; 8, one third, 12 | P11-2, P11-6 [account; lines 795 to 822 opened] |
| literature agent: price a question; an article | $1 to $3; $4.48 and 491.5 s | P11-1, P11-9 [account] |
| literature agent: tokens a paper by two parsers | 16,040 and 8,903 | P11-10 [account] |
| laboratory planner: commands; turns in the game | 4 (a fifth in one study); 20 | P07-1, P07-10 [account] |


## S5b

### (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| one genome through the standard pipeline on one node | about 120 h; the four middle stages over 110 h | X-074 lines 156 to 158, 373 to 375 |
| one genome's data at 60-fold coverage | about 1.4 billion reads, about 600 GB raw, 225 GB compressed | X-074 lines 331 to 337 |
| the same sample in three stores | 234 GB, 112 GB, 185 GB; a smaller one 14.5, 3.6, 11.4 GB | X-074 lines 1867 to 1881 |
| machine prices in the thesis | 6.20 dollars an hour (32 processors, 244 GB); 0.70 (8 processors, 61 GB) | X-074 lines 1805 to 1810 [opened] |
| the workflow engine's rate on one workstation | "roughly 35 000 processes per hour" | X-088 lines 992 to 998 [opened] |
| a runner taken as lost | after two heartbeats missed in a row; the interval is not given | X-088 lines 787 to 788 |
| a stored table of all paths | 226 million rows, 200 GB, at one million nodes | X-088 lines 839 to 841 [opened] |
| a document per entry against a row per fact | 25 times smaller; 1.5 times smaller than the raw files; one query 75 times faster in all, 6.5 in the database | X-088 lines 873 to 886 [opened] |
| the database of that benchmark | 7,318,371 nodes | X-088 lines 853 to 855 |
| the project's own upkeep | 42 migrations per back end; over 1,000 tests on each commit; 47 plugin packages, over 90 codes, about 80 workflows | X-088 lines 653 to 654, 627 to 628, 685 to 687 |
| prices used for two models | 3 and 15 dollars a million input and output tokens; 0.03; a run 0.07 against 0.00066; a person 4 to 12 dollars a question | X-068 lines 588 to 590, 628 to 631 |
| step caps of the agent framework | 10 steps; 18 in one environment | X-068 lines 465 to 466 |
| the worth of outcomes in two environments | right 1, wrong -1, unsure 0.1 | X-068 lines 1219 to 1223 [opened] |
| sizes of its task sets | 7,473 and 1,319; 112,779 with 7,405 for evaluation; 248 (49 held out); 500 and 150; 40 | X-068 lines 315 to 416 |
| the robot laboratory's run | 17 days; 57 targets; 36 made; 353 experiments; 105 recipes gave their target | X-071 lines 15 to 16, 121 to 123, 340, 153 to 154 |
| its exception rate | "about 3.9% over 1.5 years of operation" | X-071 lines 515 to 516 |
| its capacity | four furnaces of up to eight samples; a 4 h hold; an 8-minute scan | X-071 lines 486 to 488, 185, 509 |
| its reading ensemble | 100 networks, half of the connections dropped | X-071 lines 527 to 532 [opened] |
| its knowledge base and store | 33,343 procedures from 24,304 publications; 88 pairwise reactions recorded | X-071 lines 496 to 497, 206 to 208 |
| the laboratory software's sessions | 100 experiments in about seven hours; 25 a session in two cases; 200 emulated runs for a comparison | X-070 lines 433 to 435, 293 to 294, 493 |
| accelerator machines, hourly, as printed | 32.8 dollars for one 8-accelerator type; 12.24 (4) to 24.5 (8) for another; on the second cloud 7.4 (2) to 29.4 (8); processor machines 1.36 and 1.75 | X-080 line 579 [opened] |
| host processors per accelerator | 12, fixed on the clouds; the gain ends after 48 at 8 accelerators (one program) | X-080 line 582 [opened] |
| the ceiling of that software | one system, 8 accelerators | X-080 line 615 |
| agreement of the fast programs with the originals | about 99.5 %, from earlier studies | X-080 line 121 |
| the planning tool | a stop set of 17,422,831 items; 7.1 s to a first solution, 38.7 s for a search; 55 of 100 solved | X-063 lines 166 to 172, 263 to 264 |
| its code, against the other tool's | 1,095 core statements (2,336); complexity 2.2 (3.4); Halstead effort 22.0 (116.8); over 85 % covered by tests | X-063 lines 256 to 259 [opened], 151 |
| the platform's workflow fan-out (documentation, not exercised) | a hold of 5,000 ms; 16 agents at once (1 to 256); 4,096 items a call; 1,000 agents a run; 6 attempts on a stall | `B\cc-docs\workflows.md` lines 354, 365 to 368, 433 [opened] |
| the platform's cache | the match is exact; "There is no per-file or per-segment caching" | `B\cc-docs\prompt-caching.md` line 17 [opened] |
| another vendor's helper defaults | 30 turns; 10 minutes | `B\gemini-subagents\subagents.md` lines 371 to 372 [opened] |
| tokens of a helper system, a vendor's figure | about 4 times a chat for one agent, about 15 times for a system of helpers | `B\anth-research-system\multi-agent-research-system.txt` line 47 [opened] |
| one coding project by 16 sessions | nearly 2,000 sessions; 2 billion input and 140 million output tokens; 100,000 lines | `B\anth-c-compiler\building-c-compiler.txt` lines 40, 115 [opened] |
| a swarm on one code base | about 1,000 commits an hour at the peak; 10 million tool calls in a week; over 70,000 conflicts in one system, under 1,000 in four hours in its successor | `B\cursor-selfdriving\self-driving-codebases.txt` line 158; `B\cursor-swarm-econ\agent-swarm-model-economics.txt` line 182 [opened] |
| a retrieval helper | at most 4 turns of up to 8 calls; served at over 2,800 and over 650 tokens a second | `B\cognition-swe-grep\swe-grep.txt` lines 76, 82 [opened] |


## S6a

## (b) Plain facts and limits that are not mechanisms

| fact | value | place and how known |
|---|---|---|
| price of reading stored strands | "roughly $120/GB" | X-016 lines 12 to 14 [account] |
| length of a written strand | up to 300 bases | X-016 line 54 [account] |
| the world's data | 30 to 64 zettabytes in three years; 180 expected by 2025 | X-016 lines 32 to 33 [account] |
| a diluted experiment that still decoded | about 1,300 reads per strand | X-016 lines 87 to 92 [account] |
| one sequencer's throughput | "25Gb per day" | X-007 lines 286 to 289 [account] |
| human cell: starts prepared, used, time, in work at once | about 100,000; 20 to 30 %; about 10 h; about 10 % | `courtot2018-dormant-origins` lines 15 to 35 [opened] |
| a bacterial copying enzyme | "~1000 Nt/s and over 150 kb without falling off" | `jak-replication` line 63 [opened] |
| copying enzymes per copying machine | 3 the most common, against a "naive picture" of 2 | `bionumbers-copytime` line 17 [opened] |
| the damage sensor lost | "as many as 50% of all cancers" | checkpoints line 209 [opened] |
| the standing set | 10^7 or more clones; up to 10^9 antibodies; over 100,000 receptors a cell | `immune-kaiser-bcells` lines 11 to 12 [opened] |
| life of output cells | "months or years" in the marrow; "only around a year" at the body's surfaces | `immune-kaiser-memory` line 13 [opened] |
| cells carrying one self-binding element | about 5 % of human B cells | `ora-germinal-centre-A` lines 276 to 278 [opened] |
| output of the simulated centre | under 200 cells (under 8,000 scaled to three dimensions) | `arxiv-qbio-0611046-gc-selection` lines 636 to 637 [opened] |
| end of the simulated reaction | about day 21; output at day 12 about 6 times that at day 6 | the older account, B10 item 1 [account] |
| helper proteins at rest | one family "makes up 1-2% of cellular protein" | `mdpi-2024-heat-shock-response` lines 465 to 467 [opened] |
| the overload switch in yeast | a high resting level, "induced 10-15-fold by heat shock" | the same, lines 136 to 138 (printed twice over each other; this figure legible) [opened] |
| removers of the destruction tag | "approximately 100" in humans | the same, line 917 [opened] |
| a membrane channel's two shut-offs | fast 1 to 2 ms, slow 100 ms | `libretexts-14-5-steady-state` line 267 [opened] |
| the cage | two rings of seven units; 7 units of fuel a stay; about 10 % of new chains | `mdpi-2025-catalyzing-protein-folding` lines 161 to 171 [opened] |


## S6b

### (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| least approach by sector | 3 to 5 C low-temperature; 10 to 20 C chemical and petrochemical; 20 to 40 C refining | pinch 647 to 657 [opened] |
| reported savings from the targeting, conditions not given | fuel up to 25 %; energy 10 to 35 %, water 25 to 40 %, hydrogen up to 20 % | nptel 208 to 212, 231 to 235 [opened] |
| design by optimisation against case studies; speed of simulation | 1 hour against up to 2 weeks; 4 to 6 orders of magnitude in 20 years, about 3 from algorithms | biegler 74 to 81 [opened] |
| share of a plant's investment in instruments and control | 30 % | course 1, 96 [opened] |
| incidents at start-up against normal running; share in rare operations (refining) | five times; 50 % | csb 14 to 20 [opened; the digest's citations] |
| integrity levels on demand | level 1: 1 in 10 to 1 in 100; 2: to 1 in 1,000; 3: to 1 in 10,000; 4: to 1 in 100,000 | pfd 154 to 159 [opened; exponent signs lost, read from the factors] |
| integrity levels in continuous use, per hour | level 1: 10^-6 to 10^-5; level 4: 10^-9 to 10^-8 | pfd 166 to 171 [opened; read the same way] |
| the line between rare and frequent demand; shortest feasible test interval | one demand a year; 3 to 6 months | pfd 106 to 109 [opened] |
| the most that may be claimed | 10^-6 on demand, 10^-9 an hour for the best system; ordinary control not better than 10^-5 an hour; a person 0.1 typical, 0.01 best | comah 172 to 178, 286 to 289, 758 to 761 [opened] |
| a person's response by time available | 0.1 at 10 minutes, 0.01 at 40 minutes | report 3529 to 3531 [opened] |
| one, two independent, two not fully independent operators | 1 in 10,000; 1 in 100,000; 6 in 100,000 | report 3552 to 3554 [opened] |
| levels across 300 functions of one platform | none 281; level 1, 18; level 2, 1; levels 3 and 4, 0 | pfd 202 to 212 [opened; columns shifted] |
| functions assessed a day | about 25 by the coarse method, about 5 by the exact one | pfd 616 to 618 [opened] |
| target likelihoods by severity (one company's example) | serious under 3 in a million a year; extensive under 2 in a million | pfd 282 to 291 [opened; row borders as extracted] |
| life of a catalyst | from 10^-6 to 15 years; a charge has to last 3 to 5 years | catalyst 1731, 1736 [opened] |
| decline in one service | 20 % lost in 14,000 h; action at 50 to 60 % lost; design floor 65 to 75 % | catalyst 2805 to 2807, 2852 [opened] |
| renewal | 60 % of the price of new; 3 to 7 times; partial renewal gives back up to 85 % | catalyst 2995 to 3003, 3033 [opened] |
| a replacement | 2 to 7 days; needed within 2 to 3 years | catalyst 2876 to 2877 [opened] |
| replacement at a fixed interval where the loss is steady | every 3 to 12 months | ACC-O1, O1-28 [account] |
| tests of wear | 50 g and 20 h; 5 g and 1 h; 10 g and 30 minutes | catalyst 1622 to 1629 [opened] |
| order of the two laws of decline | 3 to 15 (the law that ends at zero); 1 or 2 (the law with a floor) | catalyst 908, 920 to 921 [opened] |
| the amount of a deposit does not give the loss | "structure and location ... are more important than its quantity"; in one study 90 % of the deposit sat where the damage was not | ACC-O1, O1-11, O1-15 [account] |
| a harmful level can lie under what can be measured | half coverage at 1 to 10 parts in a billion, "the lower limit of our present analytical capability" | ACC-O1, O1-6 [account] |
| the catalyst text differs with itself | poisoning "Usually" reversible (table) and "irreversible" (conclusions) | catalyst 1719, 3227 to 3228 [opened] |
| two cited findings on burn-off differ | rate "strongly dependent on the nature of the coke"; rate "independent of ... coke type" | catalyst 2551 to 2554, 2655 to 2657 [opened] |
| the pinch text differs with itself | heating 1,710 and cooling 280 (lines 246 to 247); the reverse at line 611 | pinch [opened] |
| half-lives and delays in a cell | messenger about 7 minutes; proteins hours to days; synthesis tens of seconds | MIT 2159 to 2171 [opened; table mixed] |


## S7

## (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| internal nodes of an oct-tree | about 0.3 N near-uniform, about 0.65 N clustered; about N for a binary tree | GADGET-2 lines 449 to 450 [opened] |
| a fully threaded tree | 0.65 x 8 x 4 ~ 21 bytes a particle | GADGET-2 line 468 [opened] |
| cells against leaf capacity | c_m = 0.50, 0.52, 0.55, 0.58, 0.63, 0.78 for m = 1, 2, 3, 4, 5, 20; terminal cells 7 times internal | Salmon Table 2.1, eq. 2.20 (P14-12, P14-14) |
| depth constants | d_m = 5.2, 4.1, 4.0, 4.1, 4.2, 5.2 for the same m | Salmon Table 2.1 (P14-14) |
| one body, one cell | 8 words, 19 words; 17.5 N words in all | Salmon 8.2.4 (P15-14) |
| uses per step, tree code at theta 0.8 | 15 to 35 N log2 N; the node-to-node method 1752 N; crossover put near N ~ 10^15 | Salmon lines 1149 to 1155 [opened] |
| uses per particle, GADGET-2's tests | 200 to 4,000 | A9-066 [account] |
| interaction lists at one-box separation | 3, 27, 189 in one, two, three dimensions; 875 with 125 near in the original 3-D form | P17-6, P17-11, P17-18, P17-19 |
| a leaf | about 100 points "often reasonable"; 6 in Dehnen 2002; shared-list groups of about 64 | P17-60; P16-42; Barnes 2026 line 2377 [opened] |
| exact sums kept below | pair counts 3 (before the test), 128 cell-body, 16 cell-cell, 64 within a cell | P16-41, eq. B.1 |
| limits in the guide's code | 32 levels at most; list space 0.75 x 216 x depth x theta^-2.5; overflow stops the run | O6-2, O6-9 |
| the shared list's cap | 20,000 particles and cells by default | Barnes 2026 line 2342 [opened] |
| safe opening angles | under 1/sqrt(3) (centre, Cartesian), under 1 (centre, L-infinity), any (edge), under 2/sqrt(3) (offset rule) | Salmon lines 5085 to 5129 [opened]; P16-3 |
| accuracy accepted | rms of a few 10^-7, maximum ten times (collisional); a few 10^-3 (collisionless); about 1 % at theta 1 with quadrupoles | P16-24; P16-45; P17-73 |
| the largest parallel runs of 1991 | 180,000 bodies, 512 processors of 512 kbytes, speed-up over 380, overhead under 35 % | P15-13, P15-22 |
| constants of that code | e ~ 0.006 s a body; c ~ 0.2 s a kbyte of copied data | P15-12; Salmon line 7061 [opened] |
| thread scaling of a node-to-node code | 80 % at 16 cores | P16-32 |
| exact sums | about 1 s a force evaluation at N = 10^4, over a week at 10^7 on one core; 20,000 bodies the practical serial limit | P17-39, P17-44 |
| block steps | the oscillation in 0.25 % of cases; three iterations needed, six used; an era costs under twice the memory and the CPU | Makino lines 162 to 166 [opened]; P17-33, P17-36 |
| two orders of the same steps | one's error grows four times slower at equal cost | GADGET-2 lines 1039, 1066 to 1067 [opened] |
| a planner's default weights | memory 400 times disk a tuple; sequential 4 times random; "no well-defined method" | N16 lines 91 to 93 [opened]; A9-005 |
| the Five Minute Rule's interval | 5 minutes (1987); about 100 s for 4 KB (1993); 62.5 s (1995) | LK lines 440 to 441 [opened]; P19-1 |
| prices of 1995 | memory $100 a MByte, disk $1 a MByte, $25 per random read a second; a block read costs a tenth of a random read per page | P19-1 |
| history kept for dropped pages | about 200 s, twice the rule's interval | LK lines 443 to 444 [opened] |
| LRU against LRU-2 | 140 pages against 60; 1,400 hot pages held at two thirds of the memory | LK lines 744, 868 to 871 [opened] |
| four policies at 1,048,576 pages, one trace | LRU 9.19 %, MQ 14.96 %, 2Q 17.88 %, ARC 20.00 % | ARC lines 4157 to 4160 [opened] |
| LRU-2's setting against cache size | 0.87 % and 4.07 % at 1,024 pages; 15.95 % and 9.03 % at 32,768 | ARC lines 575 to 615 [opened] |
| a B-epsilon tree | inserts 16 times cheaper, point reads at most twice, at eps 1/2 and B 1024; range reads 800 KB/s (4 KB nodes) against over 88 MB/s (4 MB nodes); flushes of at least 256 KB, fan-out 4 to 16 | BE lines 109 to 124, 156 to 170, 206 [opened] |
| an LSM tree | M about 5 typical; gain "nearly two orders of magnitude"; r = 460 with two parts, 23 with three; at most three parts in practice; costs $56,400 (B-tree) against $11,400 in the worked case | P19-4, P19-6 |
| a buffer tree | fan-out between m/4 and m; a buffer emptied at m/2 blocks; M of 10^6 to 10^7 and B of 10^3 | P19-11, P19-13 |
| a B-tree | order 50, a million records, 4 reads at worst; fill ln 2 ~ 69 % at random, two thirds with delayed splits | P19-21, P19-22, P19-28 |
| an R-tree | 50 entries a 1,024-byte page; least fill tried at a half, a third and 2; forced re-insertion of about 30 %; worse than a scan past about a dozen dimensions | P19-36, P19-37, P19-46, P19-47 |
| a static hash table | twice the slots of the expected items; a rebuild at twice the size | P19-50 |
| the host of 1987 | about twenty files open at once; 6 kbytes a node for one library routine | P15-33, P15-34 |


## S8a

## (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| Pressure drop across the lungs and across the body's circuit | about 10 and about 100 mmHg; the lungs' resistance about a tenth | `ACC-P35` P35-2, lines 269 to 271 |
| Pressure in the aorta; mean | 120 over 80 mmHg; 93 | `ACC-P36` P36-2, P36-4 |
| Pressure in the capillary (three texts differ) | about 30 mmHg; 35 falling to 15; 30 falling to 10, mean 17.3 | P35-7; P36-8; P36-24 (figures as the copy stands) |
| Net push across the capillary wall | 13 mmHg out at one end, 7 in at the other, 0.3 out on average; about 2 ml a minute | P36-24, lines 775 to 837 |
| The separate return (lymph) | about 120 ml an hour; "as much as 3L per day" | P36-25, line 912; P36-10, line 286 |
| Number of capillaries (two scopes) | about 10^9; about 10 billion with 500 to 700 m2 of surface | P35-6; P36-21 |
| Distance from a cell to a capillary | most within 20 to 30 micrometres; reach of oxygen 20 to 200 | P36-21; P35-27 |
| Capillary: width, wall; smallest vessel a red cell enters | 4 to 9 and 0.5 micrometres; 2.7 (another text: near 3) | P36-21, P36-16; P35-22 |
| Wall thickness over radius | arteries 0.1 to 0.2; veins 0.02 to 0.05; capillaries almost 0.5 | P35-10, lines 800 to 802 |
| Reynolds number | about 740 in a dog's aorta to 8 x 10^-4 in capillaries; smooth flow up to about 2,400, jets 300 to 400 | P35-9; P35-19 |
| Speed of the pulse wave (two texts differ) | aorta 4 to 6 m/s; or 3 to 5, large arteries 7 to 10, small 15 to 35 | P35-13; P36-18 |
| Blood | about 45 % cells by volume; about 3 cP; steady above about 100 per second of shear | P35-5; P36-16 |
| Apparent viscosity in narrow tubes | falls below about 300 micrometres, rises steeply near 3 | P35-23 |
| Share of flow below which a side branch gets no cells | 0.029; 0.058 | P35-24, lines 1469 to 1472 |
| Passage through capillary pores against water (pairing by order) | salt 0.96, glucose 0.60, albumin 0.001 | P36-23, lines 684 to 704 |
| Veins | more than 60 % of the blood; about 8 times more distensible; a loss of up to 20 % covered | P36-20; P36-17 |
| Pressure at the feet | 90 mmHg standing still, 25 walking | P36-20 |
| Alarms | below 80 mmHg; below 60 mmHg, up to 250 mmHg for up to 10 minutes | P36-36 |
| High pressure defined | mean above 110 mmHg against 90 | P36-38 |
| Wall shear stress | near 10 Pa in mice to under 1 Pa in humans; 1 to 7 dyn/cm2 in human arteries | P35-8; P35-64 |
| Turnover of the cells lining a vessel | about 30 to 300 days | P35-42, line 307 |
| Metabolic rate against body mass | exponent near 3/4; 0.88 at maximal rate (contested) | P35-44 |
| The model's network | 24 widening levels above the capillaries (two daughters), smallest mammal 25 levels and about 1 g, humans about 34 | P35-53 |
| The tree search's settings | 10^8 steps; 500 nodes about 30 minutes, 5,000 about 11 hours, one thread | P36-57 |
| Thread and nucleus | 2 m in about 6 micrometres; length to width over 10 million to 1 | `ACC-P18` P18-37; P18-17 |
| The bead | 146 or 147 base pairs, 1.65 or 1.67 turns; linker about 50 or about 80; 11 nm; the 30 nm coil unconfirmed in cells | P18-21, P18-28, P18-48, P18-23 |
| The loop motor | 1 to 3 kb a second (2024) or 10 to 50 kb a minute (2019); stays 5 to 20 minutes; stopped by 0.1 to 1 pN | S8a-20 (opened) |
| The thread's movement | about 1 micrometre in 24 hours; 0.5 Mb tries its shapes in about 40 minutes | S8a-17 (opened) |
| Grouping by kind at division | gone in under 15 minutes, back over 2 to 4 hours | S8a-21 (opened) |
| Domains at the edge | about 1,300; 0.1 to 10 Mb | P18-30, lines 173 to 180 |
| The thread's ends | 300 to 8,000 repeats of six letters | P18-27, line 614 |
| The cut of the measurement | one every 4,096 letters, about a million pieces; bins 1 kb to 1 Mb | P18-40 |
| Length over which the thread stays unbent | about 50 nm, about 150 base pairs | P18-41, line 167 |
| A text on disk that no account covers | `tree\vessels\murray1926-I` holds one file of 1,817 bytes (a stub, not the paper) | looked at, 10 December |


## S8b

## (b) Plain facts and limits that are not mechanisms

| fact | value | place and how known |
|---|---|---|
| grid modules in one animal | four in most; "probably less than 10" | P22-33, P22-43 [account] |
| step between successive module scales | 1.42 (24 ratios, 16 rats, variance 0.17); 1.64 (6 ratios, 5 rats, variance 0.09) | O6g-9 [account] |
| cells in one grid network | 1,000 to 10,000, "plausible" | `sreenivasan-fiete-2011-SI` line 1017 [opened]; P22-15 |
| integration with no outside cue | about 10 to 100 m and 1 to 10 minutes | P22-12 [account] |
| time to loss of the state by noise | about 400 s at 10^4 neurons and CV 1; 85 s where turning is free | `burak-fiete-2009` lines 383 to 385 [opened]; P22-10 |
| a range of 100,000 | 17 bits whole; 18 bits as five residues of at most 4 bits | P22-50 [account] |
| the fly's circuit | about 50 channels, about 2,000 cells, 6 inputs a cell, 5 % active, 34 output cells | A10-089 [account] |
| the fly's novelty cell | reads about 350 cells, about 20 active per stimulus; recovery about an hour | A10-096 [account] |
| learning rate of the output connections | in no text read | A10-099 |
| rat-sized layers | 200,000 at 6.25 %; 850,000 at 0.39 %; 160,000 at 2.42 % | `oreilly-mcclelland-1994` lines 311 to 317 [opened] |
| strong connections onto one CA3 cell | 52 to 87; recurrent ones about 10,000 | same text, line 685 [opened]; A10-011 |
| a replay event | 100 to 300 ms; ripples 40 to 120 ms at 140 to 250 Hz | A10-047 [account] |
| speed-up of replay | 10 to 20 in slow-wave sleep; 6 to 7 in the prefrontal cortex; 7 to 10; about 20 | `rasch-born-2013` lines 590, 600 [opened]; P29-39; A10-047 |
| counting replay | every count depends on the shuffle it was tested against; one study kept events of 100 to 750 ms with five or more cells, above the 95th percentile of three shuffles | A10-048; P29-13 [account] |
| replay rates in one study | asleep 0.019 to 0.037 events a second; awake, at rest on the track, 0.09 to 0.13 | P29-2, P29-3, P29-6 [account] |
| a stable map of a new track | after about 15 minutes of running | P29-14 [account] |
| the mark's life | lost if no sleep follows within 24 hours | P29-1 [account] |
| need for the fast store, people | a few years for facts; decades of loss with wider damage | P29-27 [account] |
| building a frame, then using it | about 6 weeks; then 2 days | P29-33 [account] |
| the turn to habit | 100 against 500 rewarded presses | `sutton-barto-cmu/text-ch14.txt` lines 1450 to 1466 [opened] |
| contacts of one dopamine cell | about 500,000 | `sutton-barto-cmu/text-ch15.txt` line 414 [seen by search] |
| targets and cells | 5 x 10^9 presentable pieces; 10^8 T cells in a mouse; one receptor binds about 5 x 10^5 | `frank2002-book` lines 2159 to 2181 [opened] |
| doubling of a responding clone | every six to eight hours | `frank2002-book` line 3311 [opened] |
| first and second response | peaks at 5 to 10 days and at 1 to 3 | A9-139 [account] |
| receptor genes | over 10^8 from fewer than 200 segments | P32-1 [account] |
| new B cells | about 10^8 a day; 10 to 15 % reach the periphery; a third pass the first test; long-lived ones 6 to 8 weeks | P33-1, P33-5 [account] |
| the rounds of rewriting | start within 1 to 3 weeks; about 90 % of lymphomas come from cells that went through activation | P33-6, P33-10 [account] |
| life of immune memory | "years or decades", by turnover without the target | `mayer2019-pnas` lines 303 to 305 [opened] |


