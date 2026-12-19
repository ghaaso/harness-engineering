# Repository clean-up and layout: what is stale, the proposed folders, the order of work (2026-12-17)

State: **steps 0 and 1 done on 2026-12-17, step 1 corrected on 2026-12-18 (820 data files put back); step 2 withdrawn;
step 3 live and the kit's v2 and v3 design folders removed on 2026-12-18; the files left on the lists sorted by reading
on 2026-12-19, nothing more found clearly stale (section 8). Sections 3 and 7 are the proposal as first written: where
section 8 or 9 says otherwise, they are the later word. Steps 5 to 8 are proposals; section 9 says where they stand.**

**The folder layout of section 4 was carried out on 2026-12-19 (section 10).** The state after it, with what was left
as it was: `REPO-CLEANUP-STATE.md` in this folder. Sections 1 to 9 are as written before the layout and name the
paths of their day. Measured on `bilal/build` at `eebf2bfd`, before any step.

## The owner's words (2026-12-17), which outrank this file

> I want all the stale stuff deleted and removed from the repo and we have to work on folder organization

With it he pasted a brief (domain-driven folders, clear boundaries, a minimal root, discoverable names, a short root
`CLAUDE.md`, an `ARCHITECTURE.md`, nested `CLAUDE.md` only where needed, active documents apart from historical ones,
safe migration in reversible batches, "Before implementing, present" the problems, the tree, the reasoning and the
plan, "Flag uncertain deletions instead of guessing") and added:

> A 2026 research paper evaluating AGENTS.md found that repository context files generally failed to improve task
> success while increasing inference costs by over 20% on average.

The paper was not read for this proposal; no figure of it is used here (r57-0014). What is taken from his remark is in
section 6.

## 1. Measured today

| What | Count | Size |
|---|---|---|
| Tracked files | 26,696 | 722.6 MB |
| of which the commit check protects (rule 1): `recovered/`, `docs/program/evidence/`, and the files the two manifests in `migration/` list | 9,196 | 431.9 MB |
| of which nothing protects | 17,500 | 290.7 MB |
| The same bytes tracked more than once (extra copies) | 5,784 | 70.9 MB |
| Screenshots (`.png`) | 1,248 | 242.6 MB |
| The git folder | | 610 MB |
| Restored archive files in this folder, ignored by git (`recovered/`) | 88,000 or so | 7.0 GB |
| Local branches besides `bilal/build` and `main` | 246 | |
| Read by every session before its first word: `CLAUDE.md` 10.1 KB, the start hook's text 9.1 KB, the memory index 16.7 KB | | 35.9 KB |

By script (`count-pointers.mjs`, `classify.mjs`, `who-points.mjs` in this folder; lists beside them).

## 2. The structural problems, with examples

1. **One folder holds four parts' work.** `research-tree/build/` has 8,521 files in 33 folders and 80 state files
   side by side (`KIT-*-STATE.md` 50 of them). It holds the kit's results (`units/kit-final`, 438 files), the session
   tool's repair (`tool-screens`, `rust-plan`, `rust-handback`), the file model's build (`model2`, `model-build`) and
   the record book's repair (`library-fix`). Little of it is the research tree.
2. **A program's source lives under documents.** The session tool's Rust workspace is
   `docs/program/monitor/round9/rust` (443 files, six folders deep); a workflow in `.github` builds it.
3. **One part in many places.** The kit: `harness-kit`, `harness-kit-v2`, `harness-kit-v3`, `harness-kit-final`,
   `research-tree/build/units/kit-*`, `docs/program/harness-kit-2026-11-25`, `docs/program/hypotheses/kit-*`. The
   session tool: `docs/program/monitor`, five `docs/program/session-tool-*` folders, four folders under
   `research-tree/build`, and `shots/`, `_cut/` and three result files at the root.
4. **Strays at the root**, committed by build units that ran from the wrong folder: `BUILD-LOG.txt`, `NOTES.md`,
   `wasm-build.log`, `L1-GATE-RESULT.md` to `L3-GATE-RESULT.md`, `shots/` (19 files), `_cut/` (23 files); and two
   local files git does not track (`o2.bin`, `test_probe.py`).
5. **Archive and live work mixed.** `docs/program/` holds 36 loose files; some are protected archive
   (`SHIP-PLAN-2026-11.md`, the product's ship plan), some are live rules (`RESEARCH-METHOD-RULES-2026-11-25.md`).
   Only the manifest tells which.
6. **Names say when, not what:** `round9`, `model2`, `top9`, `TOP8-STATE.md`, fourteen folders named with a date.
   `harness-kit-final` is a design that was never built.
7. **The entry documents are out of date.** `README.md` says the repository is private (it is public) and describes
   the extraction of 15 November. `research-tree/START-HERE.md` was last changed on 19 November. `CLAUDE.md` has two
   rules numbered 8 and a "Where things are" list of November documents. `AGENTS.md` repeats rules 1 and 2.
8. **Duplicates:** 5,784 extra copies (70.9 MB). Most are inside the protected archive; outside it,
   `research-tree/build/speedups` and `harness-kit/parallel` hold the same five files, and
   `handover/context-tree-build-2026-12-02` holds copies of 34 hooks and 64 kit files.
9. **The checks have the layout built in.** 26 of the 38 hook files name `research-tree/build`; 17 name `library/`;
   8 name the session tool's folder. In the journal 1,383 of 6,106 lines cite a path under `research-tree/build/` and
   3,490 cite `docs/program/evidence`; journal lines cannot be changed. Every move is paid for here.
10. **Local leftovers.** 242 `u/*` lines and `build`, `bilal/kit-rust-only`, `bilal/promote-first`,
    `bilal/promote-parallel`. **`build` holds 135 commits that are in no pushed line** (the session tool's repair of
    7 to 10 December, tip "land: merge u/ts-P4 into build"); `u/fp-F1a` (2 commits) and `u/tr-U6` (1) are in neither
    `build` nor `bilal/build`. They exist on this PC only.
11. `work/tree.json` was committed from this PC on 13 December into `work/`, which `OWNERS.json` gives to Eashah.
    Left as it is; flagged.

## 3. What counts as stale, and what the test found

A file is stale when (a) rule 1 does not protect it, (b) nothing points at it: no journal record, no hook, no tool,
no script, no workflow, and not the index of the hand-over of 13 December, and (c) it is not part of a tree that is
read by building it or by scanning a folder (source code, test data, thought records). Test (b) looks for the file's
path, a tail of it of two or more folders, or its folder, in 1,560 files of records and code (19.6 MB).

The 17,500 unprotected files:

| Class | Files | Size | Proposal |
|---|---|---|---|
| Live: source code, test data, the record book, hooks, tools, hand-overs, hypotheses and their thought records | 6,474 | 136.2 MB | kept |
| A check or script reads it | 1,814 | 22.3 MB | kept |
| The hand-over of 13 December names it | 554 | 14.4 MB | kept |
| **A. Run output nothing points at** (screenshots 324, data files, logs 247). Corrected 2026-12-18: only its pictures and logs are stale; its data files were put back, some being the raw data of experiments (section 8) | **1,429** | **67.5 MB** | pictures and logs deleted (601 files with the root strays, 47.4 MB); list `stale-output.tsv` |
| **B. Stored output of the protocol model's runs** (`research-tree/model/results*`): the record of about 19 CPU-hours, not re-creatable byte for byte (corrected 2026-12-17, section 8 step 2; this row first said "a script writes it again") | **5,531** | **23.1 MB** | not deleted as re-creatable output; decided with class C in step 4: off the working line and readable from the tag, or kept; list `model-output.tsv` |
| **C. Papers of finished rounds that only journal records cite** | **1,359** | **21.5 MB** | leave the working line, stay reachable under a tag; list `cited-by-records-only.tsv` |
| **D. Documents nothing points at** | **294** | **4.5 MB** | uncertain: each group read before it goes; list `stale-document.tsv` |

(45 files of `research-tree/model/as-built` are counted in the first row by one script and the third class by the
other; kept.) Classes A to D: 8,613 files, 116.6 MB, a third of the tracked files.

Where class A is: finished landings (272), the session tool's old screens (209, 12.9 MB) and rejected monitor rounds
(121, 25.9 MB), replays (183, 11.5 MB), measured facts' raw files (139), unit leftovers (106), `research-tree/done`
(97). Where class C is: `model2` (243), units (208), `improve` (191), `library-coverage-2026-12-04` (144), replays
(141).

**What the test cannot see.** A path a program computes; a file read through a pattern (covered by keeping whole
live trees); a mention in a document that is not a record or code counts for nothing, on purpose: a superseded
document is not a reader.

**Not on any delete list, and why:**

- **The protected archive: 9,196 files, 431.9 MB, 60 % of the repository's size.** Rule 1, ruling r58-0009 ("nothing
  leaves `main`") and the commit check keep it; a session may not pass that check (`--no-verify` is the owner's
  call). It is also not renamed here: its manifests record each file's path and hash, and 3,490 journal lines cite
  its paths. If it is to leave the working line, that is one decision of his: a tag keeps every file reachable, the
  commit is his to pass.
- **The 7.0 GB of restored archive files** in `recovered/` on this PC (not in git): `tools/restore_artifacts.py`
  restores them from the release. His word needed; disk only.
- **FixFlow's skills and helper types** (`.claude/skills`, `.claude/agents`: 120 protected files, switched off by
  the settings). Product material, but archive.

## 4. The proposed layout

Three kinds of folder: a **part** (a thing we build: its code, its results, one file of current facts), **shared**
machinery, and the **archive** (frozen, paths unchanged).

```
(root)             CLAUDE.md   README.md   OWNERS.json   .gitignore   .gitattributes
.claude/           hooks, settings, the lean helper types              place fixed by Claude Code
.github/           the session tool's build check                      place fixed by GitHub

PARTS
harness-kit/       the kit (speed)
  README.md  ORCHESTRATION.md  RESULTS.md  RULES.md  setup.*          as today: on main, the teammate's entry
  parallel/  rust/  unseen-code-test/                                 as today
  CURRENT-FACTS.md                                                    from research-tree/build/KIT-CURRENT-FACTS.md
  design/                                                             from harness-kit-final (v2 and v3 removed 2026-12-18, section 8)
  results/                                                            from research-tree/build/units/kit-*, formula-paper
session-tree/      the session tree (quality as a window fills)
  tester/                                                             from research-tree/build/ctree-tester
  design/                                                             from docs/program/hypotheses/context-tree*
  results/                                                            from research-tree/build/units/context-tree-2, ctree-audit
session-tool/      the session tool (shows the running sessions)
  rust/  tool/  checks/                                               from docs/program/monitor/round9/rust, tool, migration
  review/                                                             from docs/program/session-tool-* (what is kept)
file-model/        the file-prediction model, graphs and embeddings
  hypotheses/  learning/                                              from docs/program/hypotheses (model, data), learning
  build/                                                              from research-tree/build/model2, model-build
research-tree/     the research tree (protocol, trusted scripts, protocol model: built, not run)
  tcb/  model/  spec/  e2e/  lane/  tools/                            as today
  PROTOCOL.md                                                         from docs/program/RESEARCH-TREE-PROTOCOL-v2-2026-11-16.md

SHARED
library/           the record book: journal and board                 stays (a journal file cannot be renamed)
tools/             repository tooling: journal tool, commit check, promotion, git hooks
rounds/            a build round in flight: briefs, plan, state       today research-tree/build; empty between rounds
handover/          accounts written for the teammate                  as today
docs/              method rules and research direction (six files); MOVED.tsv; this folder

ARCHIVE            frozen, never edited, paths unchanged
recovered/   case-studies/   ops/   references/   migration/   docs/program/

work/              the teammate's
```

Tracked root folders: 19 today, 18 after (13 if the archive leaves the working line). The number hardly changes; what changes is that each folder has one purpose. Root files: 12 today, 5 after.

## 5. Why, change by change

| Change | Reason | What it costs |
|---|---|---|
| A folder per part | A part's code, results and facts change together; today the kit is in 7 places and the session tool in 13 (section 2, problem 3) | the moves below |
| `docs/program/` becomes archive only; live work moves out | The archive cannot move (manifests, the commit check, 3,490 citations), so the boundary is drawn by moving the rest. After it, "is this protected?" is answered by the path | 2 hook files name `hypotheses` and `learning` |
| The kit keeps the name `harness-kit` and its top-level files | `main` holds it and the teammate's set-up runs from it | none |
| The three kit design folders go inside the kit | One kit, its designs in order; "final" stops reading as the current one | no hook names them |
| `library/` and `tools/` stay | The commit check refuses a renamed journal file; 17 hook files and 15 tools name `library/` | none |
| The session tool leaves `docs/` | Source code is not a document; the path loses four levels | 8 hook files, the workflow, the Rust build folders outside the repository. **Blocked today:** its own gate refuses any commit that touches it while its level check fails, and it has uncommitted changes |
| `research-tree/build` becomes `rounds/`, emptied when a round closes | The name is wrong for what it holds; finished papers stop piling up beside live state | 26 hook files and 12 tools, each with tests. Worth it only when the next build round from this PC is planned |
| One file of current facts per part; finished rounds' state files leave | 80 state files side by side; a superseded figure keeps travelling (his note of 11 December) | the fan-out gate reads a running session's state file from the rounds folder; only finished ones go |
| Deleted and moved paths are listed in `docs/MOVED.tsv` (old path, new path or "deleted", tag) | Journal lines cannot be changed; the list and the tag answer a citation in one step | one file; one line in `library/lookup.sh` |
| No history folders | A dead file that stays in the tree is still found by every search; the tag keeps it without that | a cited old file is read with `git show <tag>:<path>` |

## 6. Context files

The mechanism, without the paper's figures: a file that every session loads is paid for in every session, and what
it tells a session to do is done whether the task needs it or not; a description of the folders helps only where
the folders do not explain themselves. So:

- **No `ARCHITECTURE.md` and no nested `CLAUDE.md`.** The layout above is the architecture; a part's `README.md`
  is read when a session works in that part.
- **`CLAUDE.md` keeps the rules** (they cannot be worked out from the code) **and loses the lists.** "Where things
  are" (15 lines of November documents) becomes a ten-line map of the tree as it is today (each later move changes one
  line of it); the two rules numbered 8 become one; the machine notes stay. Written on 2026-12-17 and live
  since 2026-12-18: 10,111 bytes to 9,193, not the half first estimated here. The rules are 4,854 bytes of the
  draft and none was cut; the lists were about a quarter of the old file.
- `AGENTS.md`: rules 1 and 2 say the same and the draft readme carries its two tool names, so it can go. Left in
  place for now: other agent tools read a file of that name by convention, and whether the teammate uses one is not
  known.
- `README.md` is rewritten for a person: what the repository is, the parts, the archive, how to check a clone.
  `research-tree/START-HERE.md` (last changed on 19 November) is left for the research tree's own step.
- The start hook's table (9.1 KB) is the record book's; not changed here. Flagged: it is the second largest text
  every session loads.

## 7. Order of work, by effect and risk

Each step is one commit on `bilal/build` and can be reverted alone. `main`, the teammate's files and branches, the
archive and the journal are not touched by any step. Checks run before and after each step: the hook tests
(`.claude/hooks/*.test.mjs`, `selftest.mjs`), the tools' tests, the record book's tests, `harness-kit/check-clone.mjs`
and `setup.test.mjs`, and `count-pointers.mjs` (no hook, tool or script may point at a path that is gone).

| Step | What | Needs |
|---|---|---|
| 0 | **Save point.** Tag the tip `archive/before-tidy-2026-12-17`; tag the three local lines that hold unsaved commits (`build`, `u/fp-F1a`, `u/tr-U6`); push the tags | his yes (a push) |
| 1 | **Class A and the root strays** deleted (1,429 files and the 47 at the root; `NOTES.md` moves to the file model: it is a fetch record). `docs/MOVED.tsv` started | his yes |
| 2 | **Class B**: withdrawn as a step of its own (section 8). Its files are decided with class C in step 4 | |
| 3 | **Entry documents**: `README.md`, `CLAUDE.md`, `AGENTS.md`, `START-HERE.md` as in section 6 | his reading of the new `CLAUDE.md` before it is committed: it binds every session |
| 4 | **Class C** leaves the working line; **class D** read group by group, a short list of what is kept | his yes on class C; D's list shown first |
| 5 | **Moves no check depends on**: kit designs into the kit; kit, tree and model results to their parts; the live documents out of `docs/program` that no hook names | steps 1 to 4 |
| 6 | **Local lines**: the 246 local branches deleted, each only after every commit of it is in a pushed line or under a tag | step 0 |
| 7 | **Moves that change hooks**: `hypotheses` and `learning` (2 hooks); `research-tree/build` to `rounds/` (26 hook files, 12 tools) | when the next build round is planned; an Opus builder, the tier routes |
| 8 | **The session tool out of `docs/`** | its level check passing, or his word on its gate |
| his word | The archive (431.9 MB) out of the working line under a tag; the 7.0 GB of restored files off this PC | section 3 |

Not known: whether Eashah's clone or scripts read any path that classes A to D remove (her pushed files name none:
`work/`, `tools/run_checks.sh`, one workflow); what `o2.bin` is.

## 8. What was done (2026-12-17; his word: "Yes, start", to the first step as described to him)

| Step | State | What happened, and where it differs from section 7 |
|---|---|---|
| 0 Save point | done | Two tags made and pushed: `archive/before-tidy-2026-12-17` (the tip `eebf2bfd`, already public) and `archive/session-tool-repair-2026-12-10` (the local line `build`, tip `e82ee016`: 138 commits and 453 file versions that no pushed line held). Before the push the second was scanned: no secret by pattern, no e-mail address, every name it shares with the private key file already in the public tree, its session-id strings made-up test values, its built pages interface text only; all its paths but one build stamp are paths already public. **Not tagged:** `u/fp-F1a` (2 commits) and `u/tr-U6` (1), scanned with it and clean; they are still local lines, to be tagged before step 6. |
| 1 Run output and root strays | done, in this commit | 1,421 files, 67.4 MB: the 1,429 of class A less 15 under `research-tree/build/model2` and `model-build` (that folder has its own gate; they go with the file model's step), plus the 47 at the root (`BUILD-LOG.txt`, `wasm-build.log`, the three gate results, `shots/`, `_cut/`). Six of the root files are cited by 10 journal lines in all; `docs/MOVED.tsv` gives each deleted path and the command that reads it from the tag. Checked before deleting (`make-delete-list.mjs`): none protected, none the teammate's, none in the session tool's gated folders, none changed in the working folder, none named in the 24 other lists under `migration/`; no unit or replay folder goes entirely, so the owner-report hook's list of names is unchanged. 46 folders go entirely. |
| Left at the root | | `NOTES.md` (a fetch record of the model build: moves with step 5); `o2.bin` and `test_probe.py` (not tracked; kept local by name in the local exclude file, so left). |
| 2 Model-run output | **not done; nothing deleted** (his word: "Yes, go on", to the step as described to him: delete only if a second run gives the same bytes) | Read before any run: every stored part file records its own clock times, seconds, memory use, the host name and the Node version (`seconds`, `wall_seconds`, `peak_mb`, `max_rss_mb`, `started_at`, `finished_at`, `host`, `node`), so no second run can give the same bytes. The condition he approved cannot be met, so no run was made: its result would change nothing. The stored output is the record of about 19 CPU-hours: `results` 5,164 files, 14.8 h (53,447 cpu-s, 3.43 billion states, the ladder run of 17 November); `results-ladder` 154 files, 3.2 h; `results-as-built` 0.3 h; `results-build` 0.4 h. Scripts in `research-tree/model` write only the first two; no script there writes the other two. **"A script writes it again" was wrong in the sense that matters.** It was taken from the proposal of 25 November without reading the scripts. Three journal lines cite the stored output. Each part file carries this PC's host name, public since those files were first pushed. |
| 3 Entry documents | **live since 2026-12-18** (his words: "Push and go on", then, after the two drafts were sent to him as files, "Yes, make live") | The three commits were pushed first (tip `f496325b` on GitHub). The drafts (9,193 bytes against 10,111 for `CLAUDE.md`; 4,655 against 5,974 for `README.md`) were copied over the live files byte for byte and the draft copies removed. `AGENTS.md` and `research-tree/START-HERE.md` are unchanged. No test was run for this step: no hook, tool or script reads the text of either file. The new root instructions: every rule and every record id kept (checked by script: the only words of the old rules missing from it belong to dated history notes); the two rules numbered 8 merged into one; rule 1 names the files the manifests list, as the commit check already enforces; rule 4 gains one sentence (a commit is public too); "Where things are" is a ten-line map of the tree as it is today. Rule 10's text (553 bytes) is also given by the reminder hook when he names the method (1,377 bytes); it was left in. The readme draft: the parts and where each one's state is written, the archive and how to restore and verify it (the release's address corrected to the repository's present owner), working here. Every path both drafts name exists. **Found:** the old readme calls the data release private; the repository is public and so is the release (8 files, 3.2 GB). |
| Older kit designs | **v2 and v3 removed 2026-12-18; v1 kept** (his words, sent while step 3 was being committed: "also the harness kit 1 2 3 all other than the final design are also stale then? if yes delete them locally and from main branch and keep the useful info and the experiments and their results cuz they're valuable research work") | Answered kit by kit. **v2 and v3: stale, removed** (9 files). Each was replaced by the next design; no hook, tool or script reads either; neither was ever on `main` (checked on GitHub's `main`: 0 files of each), so nothing was deleted there. Nothing of the designs leaves the tree: every file of `harness-kit-v2/` has the same bytes in `handover/context-tree-build-2026-12-02/03-architecture/kit-v2/`; `harness-kit-v3/ARCHITECTURE.md` has the same bytes as the v3 hypothesis record in `docs/program/hypotheses/`, and its two diagram files as those in `docs/program/hypotheses/kit-redesign/` (each checked by hash against the tag); only the v3 folder's reading guide (2.4 KB) is now in the tag alone. `docs/MOVED.tsv` has a row for each. **v1 (`harness-kit/`): not stale, kept on both lines.** It is the kit that is set up and in use: the helper rules, the set-up, the data that six hook files name, and the experiments and results he asked to keep (`RESULTS.md`, `parallel/`, `unseen-code-test/`); on `main` it is 93 files and the teammate's entry. Kept, and where: the four kits side by side on the seven measures, `research-tree/build/units/kit-final/compare/COMPARISON.md`; kit v3's test, `research-tree/build/KIT-CURRENT-FACTS.md` and the hand-over of 13 December. Three pointers now name the kept copies: `CLAUDE.md`, `README.md`, `harness-kit-final/README.md`. About 78 dated documents and 6 journal lines still name the old folders; they are records and were not edited. |
| Step 1 corrected | **820 data files put back on 2026-12-18; 601 pictures, logs and root strays stay deleted (47.4 MB)** | A finer check (`recheck-step1.mjs`) looked, for each deleted file, for program code in the same area that names the file or its folder; `count-pointers.mjs` had only seen paths of two or more segments. It found that the "data files" of class A included the raw data of experiments and measurements: judge verdicts and tallies of the replays (180 files), the raw output of measured facts (136), unit data such as a predictions file and a known-failing list (101), the tree's first run (97), the coverage audit's samples (44), the suite runs (11). No record cited them by path, but they are what results rest on, and the owner's words of the same day are to keep the experiments and their results. Rule applied: of step 1's files, only pictures (png, jpg), logs (.log) and the root strays stay deleted; every other file (json, jsonl, txt and the like: 820 files, 20.0 MB) was restored from the tag at the same path with the same bytes. Put back by the same rule though they are not experiment data: 98 files of finished landings and 78 text dumps of the session tool's screens; they are decided with class C. `docs/MOVED.tsv` now lists the 601 and the 9 kit files. **What this says about classes B, C and D:** the pointer test is too weak to call a data file or a document stale. Before any of them is acted on, each group is read for whether it is the raw data or the record of a result. |
| The sort | **done 2026-12-19; nothing deleted or moved** (his words: "Yes, sort them"; to the "cap:" question, "Yes, cap 50 M") | By script (`make-sort-batches.mjs`): of the files still on lists A, C and D, 149 have the same bytes tracked at a path on no list (`sort/copies.tsv`); 2,330 were left to read. By script (`make-sort-digests.mjs`): those as 1,754 sets (one file, or the files of one folder with the same shape) in eight batches by area, a digest for each. Eight readers (kind read, Sonnet, the lean helper type; brief `briefs/SORT-READER.md`) gave each set a letter; all eight said they decided from names and first characters and opened no file, and that their process-paper calls were the weak ones. So a second reading (`briefs/SORT-READER-2.md`, four readers) took the 356 document sets first called process papers, with each document's headings and its lines that carry figures or verdicts: it moved 98 sets, 149 files, to result. Joined by `join-sort.mjs` (every set covered once; two rows the second reading gave unasked were not applied): **data of results 1,040 files (29.3 MB), reports of results 369 (4.3 MB), code 438 (4.3 MB), process papers 481 (5.8 MB), unsure 2**; with them the 149 copies and, unread, the protocol model's 5,531 result files (data of a result). The list is `sort/SORTED.tsv` (a row for each file: kind, set, list, what it is); by area and kind, `sort/GROUPS.tsv`. **What the letters rest on:** names, the first 220 to 300 characters and, for process papers, headings and figure lines; the readers opened three files in all. Good enough to keep on, not to delete on. A copy is not a file to delete: 119 of the 149 are source files of the model build that the session tree's tester also holds as test material, and both are in use. Some process papers are an experiment's own method (scoring rules written before counting). Tokens, counted from the transcripts once per message id: the twelve readers 2.15 M (0.11 to 0.27 M each, against limits of 1.0 to 1.6 M); the session and its helpers 36.5 M of the 50 M cap when the join ran. |

Tests, the same 22 files before and after (`.claude/hooks/selftest.mjs`, the 15 hook test files, the 5 tool test
files, `harness-kit/tokens.test.mjs`): the result of each is in the commit message.

## 9. Where this leaves the clean-up and the layout (2026-12-19)

**Deleting.** What was stale is gone: 601 pictures, logs and root strays (47.4 MB) and the 9 files of the kit's v2 and
v3 design folders. Of the 8,613 files the first test listed, the reading leaves 481 process papers (5.8 MB, under 1 %
of the repository's size) as the only group that could still go. Recommended: leave them. They are too few to change
how the repository reads, their letters are not a basis for deleting, and some are part of an experiment's record.
The archive (431.9 MB, 60 % of the size) stays where it is: rule 1 protects it, and sessions open it whenever a
record cites it, which 3,490 journal lines do.

**The layout of section 4.** Not carried out, and recommended to wait for the next build round from this PC:

- One folder per part moves `research-tree/build` and the session tool. 26 of the 38 hook files name the first, 8
  the second; a hook is invariant-sensitive code and each has tests.
- The hand-over of 13 December names 617 paths under `research-tree/build/units` and more elsewhere; the teammate
  works from it. A move makes its index stale.
- `harness-kit-final/` is named by about 27 live documents; moving it into the kit saves one root folder.
- The gain is for sessions that work in those folders daily. No build round runs from this PC now (the work was
  handed over on 13 December). A new round touches the hooks anyway; that is the moment.
- An estimate, not a measurement: 40 to 70 M tokens (the recorded median of one Opus builder unit with its helpers is
  32.3 M, r57-0173; the hooks are at least one such unit, the hand-over index and the moves another).

What carries "where things are" until then: the map in `CLAUDE.md`, the parts table in `README.md`, `docs/MOVED.tsv`.

**Still open, small:** the 246 local branches (step 6; `build` is under a tag, `u/fp-F1a` and `u/tr-U6` are not yet);
`AGENTS.md`; `research-tree/START-HERE.md`; the 15 held files under the model build; `work/tree.json` in the
teammate's folder.

**For the owner to know (found by the readers, not acted on):** the replays' data files hold task titles and session
ids taken from the session logs of his other projects, and by one reader's report copies of clinic report text;
they have been in this public repository since they were pushed in November.

## 10. The layout carried out (2026-12-19)

His words, to the recommendation of section 9 (wait for the next build round, because the hooks and the hand-over
name those paths): "ok so the teammate will be working on it  but we dont care i want the folder organization to be
optimized the wider harness will have to be deactivated idc".

Done the same day, by one session without helpers; the account is `REPO-CLEANUP-STATE.md` in this folder. Where it
differs from sections 4 and 7:

- **Steps 5, 7 and 8 as one move.** 9,669 tracked files in 503 operations, one commit of renames with the same bytes.
- **Finished rounds' state files did not leave the tree** (section 5 proposed that): nothing was deleted. Each part
  has a `rounds/` folder for them beside `results/` and `design/`.
- **`rounds/` at the root is the round in flight**, as section 4 says; between rounds it holds the width list alone.
- **What was learnt is `docs/learning/`**, not a folder of the file model: its 20 files cover the kit's fields too.
  The downloaded teaching material (not tracked) is beside it.
- **The session tool moved as one folder** (`docs/program/monitor/round9` to `session-tool/`), so `rust/`, `tool/`
  and `migration/` stay side by side and their relative paths hold; `migration/` kept its name. Its files still name
  the old folder and its gate still reads it (left so: its newest code is on a line with the old layout).
- **The record book's repair and audits** went under `library/` (`results/`, `rounds/`).
- **The hooks were not switched off.** The estimate of section 9 (40 to 70 M tokens, an Opus builder) assumed each
  hook rebuilt. Done instead: one name changed in eight hooks (the folder of the round in flight; for the hypothesis
  gate its three folders), the old place kept readable where a build's own clone still has the old layout, and three
  hooks tied to stopped builds left alone. The same test files pass and fail as before the move.
- **Not done:** steps 4 (class C and D leave the working line) and 6 (the local branches); the archive stays.
