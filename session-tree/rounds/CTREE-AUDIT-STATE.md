# State: audit of the session tree branch and its testing

Session d14462de
kind refute, model Opus 5.5, then Fable 5.2 (the owner switched it on 11 December when the window line was reached)
Cap 23 M tokens (13 M in the brief; raised by the owner on 11 December for the wider scope; 10.28 M were used at that
point, counted from the transcript per message id)
Started by session 048f2abc (positions design) on the owner's words of 10 December 2026. Widened on 11 December by
his words relayed by the top session (the whole testing, each part on its purpose) and his question to this session
(was the architecture properly built; are misbehaviours documented).

## Where it stands (11 December 2026): done

- Part 1, the stage 3a result: `research-tree/build/units/ctree-audit/AUDIT.md`.
- Part 2, the whole testing stage by stage, the build against the architecture (32 parts), what is written down:
  `research-tree/build/units/ctree-audit/AUDIT-WHOLE-TESTING.md`.
- The owner's page, both parts: `research-tree/build/units/ctree-audit/page.html`, published privately at
  https://claude.ai/artifact/VjGAe5b6aig4yfv1E4ZYsr (no file paths or record ids on it).
- Nothing committed; nothing of hers changed; no helper started.

## The answers in short

1. Stage 3a's 48 %: partly the design's; faults of the build and test carry about 12 to 37 of the 48 points (estimates).
2. Judged on its purpose: no. Every stage's deciding rule was tokens or time; rot was never measured; the purpose left
   the pass rule between the first design (fidelity first, a quality line) and the plan's line 207 (tokens alone).
3. Architecture built: partly. 12 parts as designed, 8 narrower, 4 never exercised in a trial, 8 not built (routing,
   the catalog, the check of names among them).
4. Misbehaviours written down: piece by piece yes (16 notes files, about 180 choices, every trial fault with cause and
   fix); the four verdicts, the job files and all run logs are on no pushed branch; no one list of departures.

## What would turn estimates into counts, and unseen verdicts into checked ones (not done; nobody asked)

On her machine: `~/ctree-build/VERDICT-0.6.md`, `VERDICT-1.8.md`, `VERDICT-2.7.md`, `VERDICT-3a.6.md`; `trial2/` and
`trial3/` (JOB.md, BINDING.md, check_done.sh, the runner); the hook logs and transcripts of the 28 trial sessions.

## Read

Her branch at 2a64d2fb: all 16 notes files under `research-tree/build/ctree/` in full; `window/` code in full;
`hook/session.py`, `hook/refuse.py`, `hook/core.py`, `hook/place.py`, `store/invalidate.py`, `store/feed.py`,
`maps/core.py` in part. Job A's plan at its base (8e52a521 on `origin/memory-bench`). The report (4 pages, as
pictures). The plan (stages 0 to 3 and the change tables), the design (D1 to D11, sections 2 and 6), the first design
(the line, the drain, part 12), the pipeline (whole), the brief (whole), `KIT-RESULTS-2026-12-10.md` (whole), the leads
file (whole, 31 leads).
