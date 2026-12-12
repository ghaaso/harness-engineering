Session 05b2c803
Cap 78 M tokens
Running now: none. All nine heads done (last ended 17:40:16 UTC); result written; nothing left running.


# How real large jobs cut under a real plan: state (started 11 December 2026)

Brief: `research-tree/build/briefs/KIT-CUT-MEASURE-2026-12-11.md` (reworked). Kind orchestrate, Opus, effort high.

## Meter
- Read before the heads (11 Dec, evening): weekly all models 68 %, weekly Fable 81 %, reset 17 Dec 06:00 UTC. Nothing of this run on Fable.

## Stages
- Stage 0, the method: being written (`research-tree/build/units/kit-cut/METHOD.md`). No head starts before its hash is here.
- Run folder: `C:/Users/User/Documents/projects/research-runs/kit-cut-2026-12-11/` (tools copied unchanged from the test by hand: run-session.mjs, session-settings.json, tokens.mjs).

## Seal (11 Dec 2026, 16:31 UTC, before any head)
Pass line re-run from a scratch folder: PASSLINE.md and passline.json byte for byte the same.
```
2cb7c9ea4e09f62e2a87eb141ca86125e41ae3671caffb71996c3227de9185f9 *harness-engineering/research-tree/build/units/kit-cut/METHOD.md
75a0aed04329a18e6a138f319ba9979c1a7b5b74d0509247b9f14328ea983c60 *research-runs/kit-cut-2026-12-11/tools/head-prompt.template.md
416d5391e2a509fd6f5c402253934d3e51fe7095fb6b4dce2747cae6ec98ce46 *research-runs/kit-cut-2026-12-11/tools/validate-plan.mjs
03b0babd044d456d12a6d3b490af9c1821ba91d8cad004d048cf181b9f9bd702 *research-runs/kit-cut-2026-12-11/tools/make-prompt.mjs
```
Nine copies prepared (w/<job>-h<k>/work, local clone removed after each); nine prompts in prompts/.

## Stage 1, wave 1 (started 16:35 UTC on 11 Dec... see logs/sessions.jsonl for exact times)
- hono-w1-3-h1, core-w2-4-h1, black-w2-4-h1 run one after another in the background (tools/run-heads.sh; logs/wave1.out).
- At the start 26 claude.exe processes were running on the PC (the desktop app and other sessions); written per head in logs/<head>.before.txt.
- During the first head: the authors' count (count-authors.mjs, one node process, under 4 minutes) ran once. Output
  `kit-sandbox/runs2/formula/final/cut/AUTHORS.md`. Note for the result: the count's places are parts of a definition
  (outline and body apart), so a plan's place is matched to all parts of one definition.
- Programs written (kit-sandbox/scripts/v2/formula/final/cut/): graph.mjs, count-authors.mjs, count-plan.mjs, recall.mjs, cut-model.mjs.
- 16:4x UTC: on the coordinating session's message, the PC is held awake (keep-awake until the session is idle; wave 1
  runs as a tracked background task of this session, so the hold lasts). Added beside the method, not into it: after
  each wave, each head's log is read for a gap of minutes between two lines (over 3 minutes flagged), and the
  system log for sleep and wake in the head's span; a head with a sleep in its span is run again in a fresh copy,
  decided before its plan is read, and the result names it.

## Wave 1 results so far (17:00 UTC)
- hono-w1-3-h1: 16:32:04 to 16:38:32 UTC (388 s), plan passes the checker: 200 places, 22 entries, no inside leans.
- core-w2-4-h1: 16:38:32 to 16:45:10 UTC (397 s), passes: 201 places, 31 entries, 10 inside leans (all doubtful).
- No sleep or wake event in the system log since 16:25 UTC; largest gaps between log lines 92 s and 189 s (each while
  the plan file was written). Neither is run again.
- black-w2-4-h1 did not start: its prompt (42 KB request) is over the Windows command-line limit (spawn ENAMETOOLONG).
  Fault in the runner, not the method: `tools/run-session-stdin.mjs` is run-session.mjs with the prompt on standard
  input (diff: three lines). Started again at about 16:58 UTC with it, same prompt (logs/wave1b.out).
- Stage 2 check on the two plans: the programs read and count them. First figures: lower (heaviest chain) 0.5 % and
  1.5 %; upper, cautious 27.5 % and 32.8 %; the plans name 29 % of the authors' places; every link added for the upper
  is a doubtful one (a body read under the cautious reading only).
- Fault found in the sealed grouping rule (written beside it): heaviest-pair-first merging lets one group swallow
  the rest (1 group on both plans). Added after the seal, reported beside it: groups by matching rounds
  (`groupsMatching` in graph.mjs). Groups are not part of the verdict.
- Checked on the running Black head: the first message in its transcript is the prompt file exactly (47,168 characters,
  the same text). All six heads still to run get their prompt on standard input the same way; the first two heads
  (Hono and Vue core, h1) got theirs on the command line. Said in the result.
- black-w2-4-h1: 16:45:54 to 16:51:23 UTC (329 s; the earlier "about 16:58" was a misreading of the clock), passes:
  285 places, 35 entries; largest gap 170 s (writing the plan); no sleep or wake in the system log. Not run again.
- Stage 2 check done on all three wave-1 plans: the programs count them (count-plan.mjs output plan-<head>.json).

## Wave 2 and the end (11 Dec, to about 17:50 UTC)
- Six heads, 16:51:41 to 17:40:16 UTC, one at a time, prompts on standard input; all passed the checker. Gaps up to
  236 s, each while a plan file was written; the only system event in the window is a security process starting
  (IsolatedUserMode, 16:51:40), no sleep or wake. No head run again.
- Blindness: flagged paths read one by one: escape characters, own folder, generated text, Python lookup. No head read
  outside its folder; only `git show` of its own two-commit copy.
- Counts: count-plan.mjs, recall.mjs, cut-model.mjs (background, about 5 minutes), report.mjs; doubtful links:
  sample.mjs and symcount.mjs on Vue core and Black (their middle figures lie on both sides of the pass line).
- Result: `research-tree/build/units/kit-cut/CUT.md` (ends DONE). All three jobs open; run sentence "the split does
  not rule the pipeline out on jobs of this kind". Page (private): https://claude.ai/artifact/GGNCBb3urhA5hDApbKvp44 ;
  its file `research-tree/build/units/kit-cut/page.html`.
- Tokens [counted]: nine heads 11.9 M; this session 33.9 M at publication of the page (its own window, mostly cache
  reads); no helpers; total about 45.8 M of the 78 M cap.
