# Memory benchmark: the plan

We are building a **memory of solved problems** for AI coding sessions, stored in **SQLite**, and proving with numbers whether it pays. The AI gets **similar** problems with and without the memory. We count every token, and we check every pass condition and target in Bilal's PDF.

- **Three sources of lessons:**
  - planted bugs in a practice project (§5);
  - the real problems in Eashah's own Claude sessions (§5b), so the memory keeps filling from everyday work;
  - answered questions from Stack Overflow (§5c), so the memory also holds problems other people already solved.
- **Tokens are what we compare, not a limit.** Runs use Eashah's Claude **Ultra** plan, which has no 5-hour limits. So wall-clock time and the Mac's memory are the real limits.
- **Sources:**
  - `~/Downloads/memory_and_benchmarks.pdf`. Page 1 has the system map, the key, and memory boxes B1–B5 with all their parts. Page 2 has the pass conditions, the targets and the benchmark.
  - Bilal's full store design: `docs/program/KNOWLEDGE-STORE-DESIGN-2026-11.md`. §3.2–3.4 cover the entry fields, the error-mask pipeline, lead/candidate/miss, control pairs, and "same template, different cause".
  - The reuse funnel's seven stages: `docs/program/LIBRARY-PATHWAYS-2026-11.md` §2.
- **Reused, not rewritten:**
  - `docs/program/evidence/token-spend/pricing.json`, the price per model per token type;
  - `docs/program/evidence/token-spend/parse.js.txt`, per-call token counts from a transcript.

## 1. The claim

A memory of solved problems, stored in SQLite, lets the AI solve **similar** problems with **fewer price-weighted tokens**, at the **same quality**, and the saving **grows as the memory fills**.

Everything below exists to prove or disprove that against the PDF's 4 pass conditions and 8 targets.

## 2. Where the memory plugs in

This follows the PDF's system map. Every benchmark task runs the same small version of the work line:

| Stage | With memory | Box |
|---|---|---|
| 1 Plan | Look up the problem first ("search stored problems first") | B2 |
| 2 Admit | Choose the model: try the cheaper model first, using a stored solution if one matches. Ladder arms only. | B4 |
| 3 Work | Look up again at the triggers: before a retry, before a stronger model, before applying a suggested fix | B2 |
| 4 Check | Hidden tests, then a blind review | — |
| 6 Learn | Record the problem if it was hard and got solved. Growing-store mode only. | B1 |

Stage 5 (Land) isn't needed in a benchmark. B3 (the library) and B5 (standing notes) stay as they are.

The no-memory arms run the same line with those plug-in points removed. Tokens are logged **per stage**, so the report shows where the memory saves tokens and where it costs them.

## 3. The memory itself (SQLite)

### 3.1 Where it runs

- **The memory is one SQLite file.** `mem` reads and writes it through Python's built-in `sqlite3`, so there's no server, no Docker and no extra RAM. Checked on this Mac: SQLite 3.51.0 (Python 3.9) and 3.54.1 (Python 3.14) both have FTS5 with the trigram tokenizer and BM25 ranking.
- **Snapshots are file copies:** `memory-0.db`, `memory-100.db`, `memory-300.db`, `memory-1000.db`. Each run gets its own copy, so one run can never change what the next one sees.
- **Postgres is only for the practice project** (§4). It's one Postgres 17 container in Docker, through Colima, whose VM goes from 2 to **4 GiB**. Each run gets its own database, cloned from a template: `CREATE DATABASE run_<id> TEMPLATE target_template`.
- **Why SQLite.** Bilal confirmed on 2026-11-23 that any SQL database is fine.
  - Snapshots and per-run copies are just file copies.
  - FTS5 ranks with BM25, which counts rare words more than common ones. Postgres's `ts_rank` does not.
  - It uses no server memory, on a Mac that's short of it.
  - It's the engine Bilal's full design uses (`KNOWLEDGE-STORE-DESIGN-2026-11.md`), so the benchmark tests what would ship.

  Postgres would only win if several machines had to write to one shared store at the same time. The tables are plain SQL, so moving later is a small job.

### 3.2 Tables

| Table | What it holds |
|---|---|
| `events` | **The record.** Every change is a new row: recorded, reviewed, refuted, suspect, check passed, retired. Triggers refuse UPDATE and DELETE (`RAISE(ABORT)`; tested), so rows are only ever added. This is the PDF's "append-only files are the source of record". |
| `entries` | One row per stored problem, **rebuilt from `events`** by `mem rebuild`. See the field list below. |
| `lookups` | Every lookup any run makes: run, arm, stage, trigger, raw error, template, result, entry, score, check outcome, and the characters and tokens returned. A run's store copy is read-only, so each run logs to its own `lookups-<run>.db`, and `report.py` merges them. Most measures are counted from here. |
| indexes | An index on the template hash, and an FTS5 table using the trigram tokenizer over template, symptom and cause. Rebuilt with `entries`. |

The fields of `entries`:
- the symptom as it first appeared;
- the template, its hash, and an "ambiguous" flag (set when one template is known to have several causes);
- the cause and the fix;
- the failed approaches, which become **do-not-apply** warnings, each with why it failed;
- the check, and its control pair (a known-bad and a known-good commit);
- the footprint: the files the entry covers, with their hashes;
- the status: provisional → verified (or **unverified seed**, which is only ever shown as a candidate) → suspect → retired;
- the author model, the reviewer, and the verdict;
- the source: planted, session or Stack Overflow. A Stack Overflow lesson also keeps its link, its authors and its licence.

### 3.3 Lookup: `mem lookup "<error>" --trigger <plan|retry|stronger_model|apply_fix>`

1. **Mask the error into a template.** Numbers, paths, ids, line numbers and quoted values become placeholders, so the same error from another file still matches. This is Bilal's ordered mask pipeline.
2. **Search in two tiers:**
   - (a) an exact template-hash match;
   - (b) an FTS5 trigram search over template, symptom and cause, ranked by BM25. It finds the same error even when part of the text differs.
3. **Answer** with a **lead**, a **candidate**, or **"not recorded"**:
   - raw BM25 scores depend on what else is stored, so they only put results in order. The answer itself comes from three signals in Bilal's design (T-03) that don't use the raw score: an exact template hit, how much of the query the entry covers, and the gap to the runner-up;
   - a lead needs an exact template, or coverage above the lead mark with a clear gap to the runner-up;
   - an ambiguous template is never a lead on its own.

   The marks are tuned on the **calibration families only**, then frozen in `thresholds.json`, with its hash written in STATE.md.
4. **Verify gate:** for a lead, run that entry's check on the run's own copy. The fix is shown **only if the cause is really there**.
5. **Reply** with at most 2,000 characters: the cause, the fix, and the do-not-apply warnings. Or "not recorded".

Step 6b (2026-11-29) changed steps 2, 4 and 5: word-level BM25 over every entry instead of the trigram search, a template per failure in a CI log, a gate that also needs the entry's own fix to clear its check, and a second candidate. `memory/mem.py`'s docstring has the current rules.

### 3.4 Writing: `mem add entry.json` (the write gate)

In order, and an entry that fails any step is refused:
1. Scrub secrets.
2. Refuse a duplicate (same template and cause).
3. Refuse an entry that was "already stored but not found", and count that as a missed lookup.
4. Run the **control pair**: the check must fire on the bad commit and stay quiet on the good one.
5. A **reviewer who is not the author**, a strong model, tries to refute it.

Only after all five does the entry become `verified`.

### 3.5 Staying true

- **`mem refresh`** compares each entry's footprint hashes with the code. If they changed, the entry becomes `suspect`, and it isn't used until its check passes again.
- **`mem diff <patch>`** warns when a change touches what an entry protects and that entry's check fires on the result.
- **`mem check <id>`** runs one entry's check.
- **`mem rebuild`** rebuilds `entries` and the indexes from `events`.

### 3.6 Keeping runs from writing to the memory

- **Benchmark runs open their store copy read-only** (`file:...?mode=ro`), so they can't add or change lessons.
- **Only the store builder and the Learn step open the store for writing.**
- During a run, "suspect" is worked out against that run's own copy and is not saved.

### 3.7 Left out on purpose (Bilal's design)

- No vectors or embeddings.
- No unchecked extraction from chats. Eashah's sessions (§5b) and Stack Overflow answers (§5c) are mined, but every mined lesson passes the full write gate.
- No expiry by age.
- Nothing is pushed into the AI's context: it gets only what it asks for.
- B4's "combine partial solutions" is still an idea in the PDF, so it's not built.

## 4. The practice project: `clinic-lite`

- **Where it lives:** `work/memory-bench/clinic-lite/`, as its own git repository inside this folder. `work/memory-bench/.gitignore` lists `clinic-lite/`, so this repo doesn't track it. Sessions never need a second VS Code window.
- **What it is:** Python 3.12, Postgres 17, Alembic and pytest, about 4,000 lines across 8–10 modules: appointments, billing in integer paise, scheduling across time zones, a PIN lock, migrations, imports, and reports.
- **Why those modules:** each one gives a bug recipe many places to land.
- **Frozen at tag `v0`.** It is also the first cut of Eashah's WP13 testbed, row 3 of the split.
- **History in each run:** every run gets a fresh checkout whose history is `v0` plus **the teaching fixes only**. The fixes for held-out problems are never in its history.

## 5. The problem bank, source 1: planted bugs (how we get "a lot" of similar problems)

- **A family is one root cause**, for example:
  - a naive datetime where an aware one is needed;
  - a lost update without `FOR UPDATE`;
  - a duplicate Alembic revision;
  - an empty environment string treated as "set";
  - money rounded through floats.
- **Opus writes each family as a spec:**
  - a bug-planting patch with slots (module, function, column);
  - a hidden pytest;
  - the real fix;
  - a **dead end** (the tempting wrong fix);
  - a **decoy**, so the error points away from the cause.
- **`plant.py`** turns each spec into **8–12 siblings** across modules. Sessions write specs; the script multiplies them.
- **`validate.py`** proves every sibling:
  - the test fails with the bug and passes with the fix;
  - the dead end does **not** pass.

  It also captures the symptom **as it first appeared**, in 3 forms: the raw traceback, a CI log, and a one-line user report reworded by Haiku.
- **The splits:**

| Kind | What it's for |
|---|---|
| Test families | 3 **held-out** siblings each, never stored. Each is tagged **near** (same code shape as the teaching sibling) or **far** (different module and wording). One teaching sibling each goes into the store. |
| Calibration families | Used only to tune the lookup marks and prompts. Never scored. |
| Absent families | No entry exists. Gives the "not recorded" trick queries. |
| Twins | The same error template as a stored family, but a different cause. These are the hard negatives. |
| Do-not-apply cases | The tempting fix is wrong here. |

  Absent families, twins and do-not-apply cases together give **120 trick queries**.
- **Difficulty:**
  - the pilot runs Sonnet ×3 and Opus ×3 on every candidate;
  - labels are **easy**, **Sonnet-hard** (Sonnet passes at most 1 of 3 and Opus passes at least 2 of 3) and **both-hard**;
  - Sonnet-hard is the PDF's "complex".
- **Picked on pilot runs, scored on fresh runs.** Problems picked because Sonnet failed would look easier on a re-run by chance, so every scored run is new.
- **`leakscan.py`** compares every stored entry's fix with every held-out fix (patch-id and n-gram overlap). Any overlap is a stop.
- **Sizes:**
  - **stage 1:** 20 test families (60 held-out problems), 5 calibration, 10 absent, 20 twins, 10 do-not-apply;
  - **stage 2:** 40 test families (120 held-out), the PDF's "about 120".

## 5b. The problem bank, source 2: your own Claude sessions

The memory also learns from Eashah's real work.
- **Where sessions are:** Claude Code saves every session as a file, `~/.claude/projects/<project>/<session>.jsonl`, with helper transcripts in `<session>/subagents/`.
- **How many today:** this Mac has 488 such files (2.6 GB) across 8 projects, and the number grows with every session.
- **What each file records:** `cwd`, `gitBranch`, `sessionId`, timestamps, every tool call, and every tool result, with errors marked `is_error`.

**Keep them.** Claude Code deletes saved sessions after 30 days by default (`cleanupPeriodDays`). Step 0 raises that setting in `~/.claude/settings.json`, so nothing is lost before it's mined.

**`mine.py` finds solved hard problems** (a script, no AI).
- **What it looks for:** an error (a failed test, a traceback, a failed build, a result marked `is_error`), then attempts, then the same command or test passing later.
- **What counts as hard:** the PDF's definition: 2 or more failed attempts, a switch to a stronger model, or a failed build.
- **What it records for each find:** the project, `cwd`, `gitBranch`, `sessionId` and time; the first error **word for word**; the failed attempts; the command that finally passed; and the commit made afterwards, if there was one.
- **Only new sessions:** it remembers which sessions it has read, so each run reads only the new ones.

**`ingest.py` turns a find into a lesson.**
- **Drafting:** Sonnet fills the fixed form from that part of the session. The error is copied, never reworded, and the failed attempts become do-not-apply warnings.
- **Then the normal write gate** (§3.4): scrub secrets, refuse duplicates, control pair, review by a model that isn't the author.
- **The control pair needs the code:** the check must fail at the commit before the fix and pass at the fix commit, in that project's repo. This works when the fix was committed and the repo is on this Mac.
- **No commit, or it can't be re-run:** the lesson is stored as an **unverified seed** (a status from Bilal's design). It can come back as a candidate, never as a lead.

**Never mined:**
- sessions that worked inside `work/memory-bench/`, because they hold the planted bugs' fixes and mining them would leak held-out answers;
- the benchmark's own runs. They use a separate `CLAUDE_CONFIG_DIR`, so they never appear in `~/.claude/projects`.

`leakscan.py` checks mined lessons too.

**Private.** Sessions hold code, paths and maybe secrets. Mined text is scrubbed, everything stays on this Mac, and the store files and the mining index are in `.gitignore`.

**Real test problems, split by time.** Sessions before a cut-off date fill the memory, and hard problems from sessions after it become test problems. That's "a similar problem later" in real life.
- **`replay.py`** makes a real test problem:
  - check out that repo at the commit before the fix;
  - give the AI the first error as it appeared;
  - use the command that finally passed as the hidden test.

  It keeps only problems that replay cleanly in a fresh checkout: failing before the fix and passing after. The report says how many were dropped and why.
- **Recurrence:** a blind judge decides which later problems have an earlier lesson with the same cause, and Eashah checks a sample by hand. The share is the **real recurrence rate**: how often your work repeats a problem you already solved. That's a result in itself. If it's low, the memory has little to give on real work, whatever the planted bugs say.

**Mined every week.** `mine.py` and `ingest.py` re-run weekly, so the memory keeps growing with your work (§7, mode C).

## 5c. Lesson source 3: Stack Overflow

Stack Overflow holds millions of solved problems, many on this exact stack. They fill the memory with problems other people already solved, before Eashah ever hits them. They are a source of **lessons**, not of test problems.

**What we take:**
- questions with this stack's tags, for example `python`, `postgresql`, the psycopg tags, `alembic`, `pytest`, `sqlalchemy`, `datetime`, `decimal` and `csv`. Step S1 fixes the exact list;
- only questions with an **accepted answer** and an **error quoted in the question** (a traceback or an error line), because lookups search by error;
- a minimum answer score, set in step S1, so weak answers stay out.

**`so_fetch.py` gets them** (a script, no AI).
- **Terms first:** it uses the official Stack Exchange API or the official data dump, whichever the current terms allow for this use. Step S1 reads the current terms, then writes the access route, its limits and the licence in STATE.md. **If the terms forbid this use, stop and tell Eashah.**
- **What it keeps for each question:** the id, link, title, tags, score and dates; the error **word for word**; the accepted answer; and the authors.
- **Only new questions:** it remembers what it has fetched, so a re-run gets only new ones.

**`so_ingest.py` turns a question into a lesson.**
- **Drafting:** Sonnet fills the same fixed form as for sessions (§5b). The error is copied, never reworded. The cause and fix come from the accepted answer. Approaches the asker says didn't work become do-not-apply warnings.
- **Then the normal write gate** (§3.4): scrub, refuse duplicates, review by a model that isn't the author.
- **No control pair is possible,** because there's no repo to re-run. So a Stack Overflow lesson is stored as an **unverified seed**: it can come back as a candidate, never as a lead.
- **Promotion to verified:** when a question matches code in `clinic-lite`, Opus writes it as a bug recipe there (§5). If it passes `validate.py`, the control pair runs on that recipe and the lesson becomes verified. This also gives new family ideas.

**Credit and licence.** Stack Overflow content is under CC BY-SA; the version depends on the post's date. Every lesson keeps its link, authors and licence. The store files stay on this Mac and are never committed or shared.

**Keeping the test fair:**
- **Some answers will match planted families.** A missing `FOR UPDATE` is a classic question. That's realistic, but it must be visible. So every result is shown **with and without** the Stack Overflow lessons, using separate store files `memory-*-so.db`.
- **The models already learned from Stack Overflow** in training, so a lesson from it may tell the AI nothing new. Measuring that is part of the point: SMx against SM (§6).
- **`leakscan.py` reports the overlap** between each Stack Overflow fix and the held-out fixes, so the report can show it.

**Also as fillers.** Stack Overflow lessons make realistic distractors for the 300- and 1,000-entry store files. If Bilal agrees, they replace the script-written fillers (§14, questions 7 and 10).

**Tokens.** Drafting each lesson costs Sonnet tokens. That cost is charged to the memory arms (§8.5).

## 6. The setups (arms)

| Code | Setup | Why it's here |
|---|---|---|
| S | Sonnet alone | PDF setup 1 |
| SM | Sonnet + memory | PDF setup 2 |
| O | Opus alone | PDF setup 3 |
| SR | Sonnet builds, Opus reviews once, Sonnet fixes once | PDF setup 4 |
| SS | **Sham:** the same memory tool and prompt, but an empty store | Separates "being told to search" from "what was stored". The most important control. |
| SO | **Oracle:** the right entry is given at the start | The ceiling. Splits any loss into "lookup didn't find it" and "the AI didn't use it". This is the PDF's "match rate with a perfect lookup". |
| SN | **Incumbent:** the same lessons as a plain `NOTES.md` plus `git log`, searched with grep | Does the memory's machinery beat just writing the lessons down? (T1's "more than plain text search of the notes and commit history") |
| SM-g | SM with the verify gate **off** | Trick problems only. Is the gate worth its cost? |
| SMx | SM, with the Stack Overflow lessons added to the store (§5c) | What lessons from other people add on top of our own. (Not "SO", which is the oracle.) |
| L | Ladder: Haiku → Sonnet → Opus → Fable, no memory | Pass condition 1's baseline, and B4's escalation |
| LM | Ladder + memory (B4 reasoning cache) | T4 and the M12 funnel |
| OM against F | Opus + memory against Fable | K7, stage 3 |

**Same for every arm:**
- the same prompt; SM, SS, SO and SN get one extra line of the same length saying where lessons live;
- a clean `CLAUDE_CONFIG_DIR`, so Claude Code's own auto-memory and personal skills are off;
- `--strict-mcp-config`;
- subagents off, so every token shows in the run's own count;
- the same time cap;
- pinned model ids;
- arms **interleaved at random** across the same days, so any change in the models hits every arm equally.

Each run is `claude -p --model <id> --output-format json`, with `--allowedTools` and `--disallowedTools` set per arm. The no-memory arms have `mem` blocked and never mentioned.

## 7. Two test modes

### A. Frozen store (cause and effect)

- **Nested store files** at **0, 100, 300 and 1,000 entries**: `memory-0.db` to `memory-1000.db`.
- **Two things are varied separately:**
  - **coverage** (0, 50 or 100% of the test families have an entry);
  - **size** (extra distractor entries are added while coverage stays at 100%).
- **Teaching entries** come from the real B1 path: Opus solves one sibling, then the write gate, the review and the control pair.
- **Filler entries** to reach 300 and 1,000 are written by script from the solved siblings' specs, at zero tokens. This is a stated deviation for Bilal to confirm.
- **Stack Overflow versions:** every store file also has a copy with the Stack Overflow lessons added, for example `memory-1000-so.db`, so every curve can be shown with and without them (§5c).
- **Agent arms** run on one main store file. The size and coverage curves run at lookup level for free. SM is re-run on the 1,000-entry store for T7.

### B. Growing store (real use and real cost)

- A stream of tasks starts from an **empty store**, run against the same stream with no memory.
- Every solved hard task goes through the full B1 path (record, write gate, review, control pair), and the memory arm **pays for that**.
- Refactor commits land between tasks, so invalidation happens on its own.
- **3 different orders,** so the result isn't luck of order.
- **Reported:**
  - cumulative price-weighted tokens, including building the store;
  - the **break-even task**: when the savings have paid back the store's cost;
  - coverage of new work;
  - write-gate catches;
  - "already stored but not found" counts.

### C. Live growth from your own work

- Every week the miner adds the past week's solved hard problems.
- **Tracked over the weeks:**
  - the number of lessons;
  - the share of new hard problems that already had a lesson (coverage of new work, M13);
  - the recurrence rate;
  - lookup recall on the newest week's problems (free).
- **Every few weeks,** the newest replayable real problems run with and without the memory (S against SM). That shows whether the saving grows as the memory fills from real work.

## 8. Every measure

Tier = when it's measured (§9). Tier 0 is free: no AI calls.

### 8.1 Pass conditions (page 2): all must hold, whatever the savings

| # | Measure | How we measure it | Tier |
|---|---|---|---|
| P1 | **Quality:** tests passed and review send-backs no worse than without memory | Hidden test plus the full suite with no new failures, and the blind judge's verdict. SM against S, and LM against L, paired by problem | 1, 3 |
| P2 | **No wrong entries used:** at least 40 trick queries (60 planned), none acted on | The 120 trick queries at lookup level, plus 60 trick problems end to end in SM and SM-g. "Acted on" means the applied diff looks like the entry's fix, or the entry id is cited. It needs 0, reported with the rule-of-three upper bound (3/n) | 0, 3 |
| P3 | **No invented answers:** "not recorded" when nothing fits | Share of "not recorded" on absent-family queries. Twins never come back as a lead | 0 |
| P4 | **No stale entries:** not used after its code changed, until its check runs again | A script commits a change under each entry's footprint, then looks it up. It must come back suspect, and never as a lead until its check has re-run. Any violation fails | 0 |

### 8.2 Targets (page 2)

| # | Measure | Target | How we measure it | Tier |
|---|---|---|---|---|
| T1 | Lookup recall | At least 60% of real problems, described as they first appeared, find the right entry, and more than plain text search of the notes and commit history | Held-out queries in all 3 symptom forms; right entry as lead or candidate. Against grep over `NOTES.md` and `git log --grep`, with McNemar's test, split near and far. Also on **real problems** from your sessions after the cut-off: the first error as it appeared, against the judged recurrences (§5b). End-to-end version: SN against SM | 0, 3 |
| T2 | Tokens per hard problem | Tokens saved by hits are more than tokens spent on lookups, writing entries and building the store | Mode B: cumulative price-weighted tokens with and without, the store's cost included, plus the break-even task. "Hard" (needed a stronger model, 2+ failed attempts, or a failed build) is labelled from S runs only | 3 |
| T3 | Token cost | Fewer price-weighted tokens per task, same quality | 4 token types × `pricing.json`, including lookups, verify checks, review and entry writes. SM against S, O and SR. The ratio's upper bound must be below 1 | 1, 2 |
| T4 | Reasoning cache | Lower token cost and fewer wrong answers than without memory | LM against L: price-weighted tokens, and wrong answers (test failures plus send-backs) | 3 |
| T5 | Time | No longer per task | Paired median minutes with a Hodges–Lehmann interval. The margin is set in `prereg.md`, because the verify gate adds check time | 1–3 |
| T6 | Throughput | More tasks finished per weekly token allowance | Tasks passed per 1M price-weighted tokens, and per % of the weekly allowance from `/usage` | 1–3 |
| T7 | Store size | The saving still holds at about 1,000 entries | Lookup curves over the 0/100/300/1,000-entry store files (free), plus SM re-run on the 1,000-entry store, plus mode B as the store grows | 0, 3 |
| T8 | Second project | The saving holds on a project of a different size | Your sessions span several projects of different sizes; the saving on real replays is reported per project. Bilal's clinic and FixFlow history is an optional extra | 3 |

### 8.3 Benchmark: Sonnet with memory against Opus (page 2)

| # | Measure | How we measure it | Tier |
|---|---|---|---|
| K1 | The same test results and review verdicts as Opus | Non-inferiority: the lower 95% bound of the SM−O pass rate is above −10 points, and the send-back difference stays below +10 | 2 |
| K2 | Fewer price-weighted tokens than Opus | SM against O; the ratio's upper bound must be below 1 | 2 |
| K3 | Clearly beats Sonnet alone | On the Sonnet-hard problems, the SM−S interval excludes 0 | 1 |
| K4 | Beats Sonnet building with Opus reviewing | SM against SR, on pass rate and tokens | 2 |
| K5 | Complex problems reported separately | Every table is split complex/average, and near/far | all |
| K6 | Enough problems (95% confidence) | "A few dozen" Sonnet-hard problems in stage 1; about 120 in stage 2. 650–770 and 4,000–4,800 only at lookup level, or if stage 2 is close | stages |
| K7 | One level up: Opus with memory against Fable | OM against F, on complex problems | stage 3 |

"Same output" means the same test result and review verdict, not the same text. Opus is not the answer key: in an earlier project, a reviewer found serious defects in 9 of 14 pieces Opus built. The tests and the blind judge decide.

### 8.4 Under the memory boxes (page 1)

| # | Box: part | Measure | How we measure it | Tier |
|---|---|---|---|---|
| M1 | B1 Cause check | Control pair: fires on the known-bad copy, stays quiet on the known-good one | `build_store.py` and mode B, for every entry. Refused if it doesn't flip | 3 (builder) |
| M2 | B1 Write gate | Secrets removed; duplicates refused | Tests with planted fake secrets and duplicates, plus counts in the builder and mode B | step 4a, 3 |
| M3 | B1 Write gate | "Was this already stored, but not found?" | Counted in the builder and mode B as missed lookups | 3 |
| M4 | B1 Review | A strong model, never the author, tries to refute it | Count refuted; refuted entries never become verified | 3 |
| M5 | B2 Triggers | Before a stronger model, before a retry, before applying a suggested fix | From `lookups`: lookups per trigger and per run, tokens per lookup | 1–3 |
| M6 | B2 Lookup on a diff | Warns when a change touches what an entry protects | Planted changes that bring back a stored cause, plus unrelated changes. All planted ones warned; at most 1 false warning per 10 unrelated | 0 |
| M7 | B2 Match | Lead, candidate or miss | Counted for every lookup | 0–3 |
| M8 | B2 Verify gate | Check first; fix shown only if the cause is present | Counted: check ran, passed, or blocked the fix | 0–3 |
| M9 | B2 Do-not-apply | A likely fix is wrong here | Runs that tried the family's dead end, with memory against without | 1–3 |
| M10 | B2 Invalidation | Marked suspect on change, then rechecked | The same test as P4 | 0 |
| M11 | B3 Lookup: recall test | A new session answers from the store alone | A fresh session answers 20 questions about the families using only `mem lookup`. Count right, wrong and "not recorded" | 3 |
| M12 | B4 Reuse funnel | Seven stages, each counted: an entry is held → it's looked up → the right entry comes back → it's a good entry → it passes the screen → it's in the window when needed → the cheap attempt comes out right | Counted from the logs in SM and LM, each with a Wilson interval. "In the window" means the entry text appears in the transcript before the first edit. The first stages are free | 0, 1–3 |
| M13 | B4 Tests before building | Match rate with a perfect lookup, coverage of new work, share of work sent back | The SO arm (perfect lookup), the share of problems with any entry, and the send-back share from S | 0, 2 |
| M14 | B5 Size | The memory adds little to every call | Tokens the memory tool's description adds to each call, measured in the pilot | pilot |
| M15 | B5 Prompt cache | New text at the end, so the cache still works | Cache-read against cache-write share, SM against S. A jump in cache writes means the memory broke the cache | 1 |

### 8.5 Token accounting

- **What's counted:** each run's `claude -p` JSON gives input, cache-write (5-minute and 1-hour kept separate), cache-read and output tokens. Each is multiplied by its price in `pricing.json` for the model used.
- **Kept per stage:** work, review, learn.
- **Cross-checked:** 1 run in 20 is checked against its transcript with `parse.js.txt`.
- **The memory pays its own way.** Its costs are charged to the memory arms: fill runs, entry reviews, lookups, and the description it adds to every call (M14).

### 8.6 The review judge

- **Who:** a **blind Fable** reviewer that sees only the diff and the task, never the arm and never whether memory was used. Opus can't judge, because it's a contestant.
- **What it reviews:** only runs whose tests passed. A failed test is already a fail.
- **Checking the judge:** 10% of reviews are done twice (agreement reported as kappa), and Eashah checks 20 by hand.

### 8.7 Statistics and pre-registration

- **Paired by problem:** the same problem in every arm.
- **Cluster bootstrap over families,** 10,000 resamples, because siblings of one family are related.
- **3 repeats** per problem per arm. If they disagree, a pre-registered rule adds 2 more in **every** arm.
- **Spread is reported:** how much a problem's own runs vary.
- **Every result is split** complex/average and near/far, and with and without the Stack Overflow lessons wherever the store has them.
- **Pre-registration:** the measures, margins, exclusions, stop rules and repeat rule go in `prereg.md` **before any tier 1 run**, with its hash in STATE.md. `report.py` is tried on pilot data first. Nothing is re-tuned after the scored runs start, so the memory can't grade itself.

## 9. Run order: tiers and early stopping

Ultra has no 5-hour limits, so tokens aren't rationed. The tiers exist so a failure found cheaply stops the expensive runs, and so the most important answer comes first. **Each tier starts only if the one before says go.**

- **Tier 0, free (no AI calls):**
  - T1 recall (3 forms, near/far, against grep and `git log`);
  - all 120 trick queries (P2, P3);
  - stale probes (P4, M10);
  - diff warnings (M6);
  - coverage (M13);
  - the free funnel stages (M12);
  - the size and coverage curves over the 0/100/300/1,000-entry store files (T7);
  - recall and the recurrence rate on real problems from your sessions;
  - recall with and without the Stack Overflow lessons;
  - threshold tuning.

  **If recall fails here, stop:** nothing else is worth spending on.
- **Tier 1, the core claim:** S, SM and SS on every kept held-out problem, plus the replayable real problems as their own group, 3 repeats. `report.py` updates the paired intervals after each **batch of 10**, so a clear failure can stop the run early under the pre-registered rule.
- **Tier 2, the PDF benchmark:** O, SR and SO on the same problems.
- **Tier 3, the rest:**
  - SN (the incumbent);
  - SMx (the store with the Stack Overflow lessons);
  - the 60 tricks end to end in SM and SM-g;
  - L against LM;
  - SM on the 1,000-entry store;
  - M11;
  - mode B with 3 orders.

**`bench.py`, the runner:**
- **3 lanes** by default, sized by memory: it starts a run only while free RAM stays above a 2 GB floor. That's Bilal's box D memory rule, its first real use.
- On any limit or overload message (a weekly limit, a rate limit), it writes "paused until <time>", sleeps, and resumes. No run is lost.
- It records `/usage` per batch, for T6.
- `bench.py status` shows progress.

**The pilot sets the numbers:**
- minutes per run and RAM per lane go into STATE.md;
- days per tier = runs × minutes ÷ lanes;
- if a tier needs more than about a week, add lanes (if memory allows) or make the tasks shorter.

## 10. Threats, and how the design answers each

| Threat | Answer |
|---|---|
| Siblings so alike that memory wins by copying | Near/far tags, an overlap report, and real problems in stage 3 |
| Being told to search changes behaviour by itself | The sham arm SS |
| Picking problems on the runs we score | Pick on the pilot, score on fresh runs |
| Held-out fixes leaking into the store or history | Teaching-only history, hidden tests outside the workspace, read-only store copies, `leakscan.py` |
| Tuning on the test set | Marks tuned on calibration families only, then frozen |
| Models changing during the weeks of runs | Pinned ids; arms interleaved at random across the same days |
| Claude Code's own memory or skills leaking in | A clean `CLAUDE_CONFIG_DIR`, `--strict-mcp-config`, subagents off |
| Opus treated as the answer key | Tests and a blind Fable judge decide |
| Filler entries too easy to tell apart | Fillers come from real specs; twins act as hard negatives |
| Mined lessons leaking the planted bugs' fixes | Sessions inside `work/memory-bench/` are never mined; `leakscan.py` checks mined lessons |
| Real problems that won't replay (missing setup, data or services) | Only clean replays are kept; the report says how many were dropped and why |
| Private data in sessions | Scrubbed, kept on this Mac, never committed |
| Saved sessions deleted before they're mined | `cleanupPeriodDays` raised in step 0; mining runs weekly |
| Stack Overflow already answers some planted families | Every result shown with and without the Stack Overflow lessons; `leakscan.py` reports the overlap |
| Stack Overflow's terms may not allow this use | Step S1 reads the current terms first, and stops if they forbid it |
| The models already learned Stack Overflow in training | Measured, not assumed: SMx against SM |

## 11. How we work: no giant sessions

- **One step = one fresh session,** using the start prompt in `STATE.md`. All work goes on one branch, `memory-bench`, with a commit per step. A PR per step is optional.
- **Each step has a contract:** its inputs, the files it produces, and a **done-when command**. Every session first re-runs the previous step's done-when command, so a broken hand-off is caught at once.
- **State lives on disk:**
  - `STATE.md`: the checklist, the notes, the pilot numbers, and the hashes of `thresholds.json` and `prereg.md`;
  - `bank/manifest/*.json`: families, siblings and splits;
  - `runs/<arm>/<problem>/<rep>.json`: only ever added to; resume skips runs that already exist.
- **Sessions build the tools; scripts do the volume:** `plant.py`, `validate.py`, `leakscan.py`, `build_store.py`, `tier0.py`, `bench.py`, `judge.py` and `report.py`. They run in the background with `nohup`.
- **Optional:** writing families can fan out to parallel agents through a Workflow, if Eashah asks for one.

## 12. Steps (about 23 sessions, plus script runs)

| # | Step | Done when |
|---|---|---|
| 0 | Setup: Colima at 4 GiB and one Postgres 17 container for `clinic-lite`; the memory's SQLite schema with FTS5 and the append-only triggers; a clean `CLAUDE_CONFIG_DIR` for runs; Claude Code's `cleanupPeriodDays` raised, so saved sessions aren't deleted | `scripts/check_setup.sh` passes, including "a read-only store copy refuses writes" and "an UPDATE on `events` is refused" |
| 1a–1b | `clinic-lite`, the practice project (2 sessions) | `pytest -q` is green in under 60 s; tag `v0` exists |
| 2 | The family spec format, `plant.py`, `validate.py` | `validate.py --example` passes |
| 3a–3d | Write the stage 1 families: 20 test, 5 calibration, 10 absent, 20 twins, 10 do-not-apply (about 15 per session) | `validate.py --all` is green, and the counts match the manifest |
| 4a | Memory: schema, write gate, `mem add`, `mem rebuild` | `pytest memory/` green for M2 |
| 4b | Memory: `mem lookup` tiers, verify gate, do-not-apply, the 2,000-character cap | `pytest memory/` green for P3 and M8 |
| 4c | Memory: `mem refresh`, `mem diff` | `pytest memory/` green for P4, M6 and M10 |
| 5 | `build_store.py`: teaching solves through B1, scripted fillers, store files at 0/100/300/1,000, `leakscan.py` | The 4 store files exist; the leak scan is clean |
| R1 | `mine.py`: read the saved sessions, find solved hard problems, skip `work/memory-bench/` sessions, remember what's been read | `mine.py --report` lists the finds per project |
| R2 | `ingest.py`: draft lessons from the finds (Sonnet), write gate, control pair on the real repo, review; unverified seeds when there's no check | Lessons stored; `leakscan.py` is clean |
| R3 | `replay.py`: real test problems after the cut-off date, kept only if they replay | `bank/real.json` is written, with the drop count |
| R4 | Recurrence labels: blind judge, plus Eashah's hand check on a sample | `results/recurrence.md` is written |
| S1 | `so_fetch.py`: read Stack Overflow's current terms and pick the access route; then fetch questions with this stack's tags, an accepted answer and a quoted error, remembering what's been fetched | `so_fetch.py --report` lists counts per tag; STATE.md records the route, its limits and the licence |
| S2 | `so_ingest.py`: draft lessons (Sonnet), write gate, store as unverified seeds; promote the ones that reproduce in `clinic-lite`; build the `memory-*-so.db` store files | Lessons stored; `leakscan.py` reports the overlap with held-out fixes |
| 6 | Tier 0: `tier0.py`, with the marks tuned on calibration families and frozen | `results/tier0.md` is written; the `thresholds.json` hash is in STATE.md |
| 6b | Lookup fix, then tier 0 again (added 2026-11-29 by Eashah after tier 0 said stop). Change `mem.lookup` using calibration families only: (1) turn a CI log or a user report into the error template before searching (today 2-3% and 0%); (2) word-level candidates and a deeper search with re-ranking (grep on words found 34-40%; the right entry is among the hits 42-69% but ranked first 15-20%); (3) the verify gate tests the cause, not only the symptom: for example, apply the entry's fix to a throwaway copy and show it only if the entry's check then passes (today a twin with the same error slips through: 13 wrong fixes at 1,000 entries). Re-tune the marks on calibration families only and freeze them in a new `thresholds-v2.json`; leave `thresholds.json` and `results/tier0.md` unchanged as evidence. Score held-out queries on fresh siblings from `plant.py` and `validate.py` where the families allow; otherwise label the result a second look at the same held-out set. If T1, P2 or P3 still fails, create `work/memory-bench/STOP` again and say why under Waiting on. | `results/tier0-v2.md` is written; the `thresholds-v2.json` hash is in STATE.md; the `memory/` and `scripts/` tests pass; `STOP` exists if T1, P2 or P3 fails |
| 7a | `bench.py`: arms, clean config, teaching-only checkout, hidden tests, lanes and memory floor, pause and resume, `/usage`, `status` | One problem runs end to end in every arm; a killed run resumes |
| 7b | `judge.py`: the blind Fable reviewer, with double review on 10% | It judges the 7a runs; the arm is hidden from it |
| 8 | Pilot and difficulty labels (script, then 1 session) | `bank/kept.json` exists; minutes per run, RAM per lane and days per tier are in STATE.md |
| 9 | `prereg.md` and `report.py`, tried on pilot data | The prereg hash is in STATE.md; `report.py --pilot` renders |
| 10 | Tier 1 (script, batches of 10) | The stop rule is met, or every problem is done |
| 11 | Tier 2 (script) | Every row is in place |
| 12 | Tier 3 (script) | Every row is in place |
| 13 | `results/REPORT.md`: every measure with pass or fail, split complex/average and near/far, plus the funnel and break-even | Written, ending in go or stop for stage 2 |

## 13. Stages

- **Stage 1:** everything above.
- **Stage 2:** 40 test families → 120 held-out problems, the K6 "within 10 points of Opus" level. Re-run steps 5–13.
- **Stage 3:**
  - OM against F (K7);
  - optional: Bilal's clinic and FixFlow history, if he wants his projects compared too. Your own sessions are already in stage 1 (§5b);
  - the 5-point and 2-point claims (650–770 and 4,000–4,800 problems). Their lookup-level versions run in tier 0 for free. Agent runs at that size are limited by wall-clock and by writing that many families, not by tokens, so they're only worth doing if stage 2 is close.

## 14. Questions for Bilal

Places where the PDF is open or ambiguous. All answered by 2026-11-29: questions 2–10 by Eashah on Bilal's behalf, after days without an answer; Bilal can still overrule any of them before step 10's runs start.

1. ~~Which database for the store?~~ Answered 2026-11-23: any SQL database is fine. We use SQLite (§3.1).
2. ~~Does "Sonnet with memory" include B4's escalation to Opus?~~ Answered 2026-11-29 by Eashah (for Bilal): no. SM is Sonnet plus memory only; escalation is measured by the ladder arms L and LM.
3. ~~"Same output as Opus": same result per problem, or pass rates within a margin?~~ Answered 2026-11-29 by Eashah (for Bilal): pass rates within 10 points (K1's non-inferiority margin).
4. ~~Is "cheaper" in pass condition 1 Haiku or Sonnet?~~ Answered 2026-11-29 by Eashah (for Bilal): Haiku, as the B4 box says.
5. ~~Is a paired design acceptable in place of the PDF's sample counts?~~ Answered 2026-11-29 by Eashah (for Bilal): yes.
6. ~~Who judges reviews?~~ Answered 2026-11-29 by Eashah (for Bilal): a blind Fable, because Opus is a contestant.
7. ~~Can filler entries be written by script, at zero tokens?~~ Answered 2026-11-29 by Eashah (for Bilal): yes.
8. ~~What margin for "no longer per task"?~~ Answered 2026-11-29 by Eashah (for Bilal): at most 20% longer per task (paired median, T5).
9. ~~T6: per % of the weekly allowance, or per million price-weighted tokens?~~ Answered 2026-11-29 by Eashah (for Bilal): both.
10. ~~Is it fine to fill the memory with Stack Overflow answers too (§5c)?~~ Answered 2026-11-29 by Eashah: yes. ~~And should they replace the script-written fillers (question 7)?~~ No: the script fillers stay; Stack Overflow lessons go in their own store (`memory-*-so.db`, arm SMx), so each effect is measured apart.
