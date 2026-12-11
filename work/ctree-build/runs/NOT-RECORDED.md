# What is missing, held back or changed

Everything else in this folder is copied as it was on disk on 2026-12-11. The stage folders keep their names from `~/ctree-build`.

## Not recorded, or no longer exists

- Stage 0 has no hook logs, done-checks or session runs: it replayed old transcripts and counted them. Its runner is `stage-0/out-run/driver.py`; its counts are `out-run/reader/counts.json` and `out-run/replay/*/replay-counts.json`.
- Stage 1's run records (`RUN-1.6.md`, `COUNTS-1.7.md`), per-run hook logs, runner and done-check no longer exist. They were in `~/ctree-build/trial-runs` and `trial-runs-2`, deleted in a disk cleanup on 2026-12-11. The run transcripts survive (in the zip), and the verdict's own recount is in `stage-1/verdict-1.8/out/`.
- Stage 2's done-check `check_done.sh` no longer exists. It sat in the job folder `~/ctree-build/trial2`, deleted the same day. What it printed for each session is in `stage-2/trial2-runs/*/s*/done.txt`; the call is at `trial2-runs/runner.py:239`.

## Not in this branch

- In the zip Eashah sends you, because it is too big for git: stage 1 `hook-1.2b/{out,bench,replay}`; stage 2 `scratch-2.8` and `hook-2.3a`; stage 3a `scratch-3a.1`, `scratch-3a.2` and `trial3/candidates`; the stage 3a stream logs `trial3-runs/*/w*/session.jsonl`; and the stage 1 and stage 3a run transcripts (`transcripts/`).
- Held back because they hold the paths and names of private projects: stage 0's per-session and per-call rows (`out-run/reader/sessions.jsonl`, `calls.jsonl`), the needs and catalog files of the four private groups (`out-run/replay/{A-twin,C-workrc,D-fomi,E-nomap}/replay-{needs,catalog}.jsonl`), `out-run/logs/` and `out-run/names/`. Their totals are in `counts.json` and each group's `replay-counts.json`. Ask Eashah if you need them.
- Not sent, because they can be rebuilt: the repo clone each run worked in (`he/`, `mt/`) and its code maps (`maps/`, about 1 GB a run). `base` in each `run.json` is the start commit; `stage-3a/trial3-runs/mkmaps.py` rebuilds the maps.
- Not sent, because only the last stage's transcripts were asked for: stage 2's transcripts and stream logs (`s*/session.jsonl`). They are still on disk.

## Changed in this copy

- Eashah's email address is replaced with `<user-email>` in the zip's transcripts and stream logs. Claude Code adds it to every session.
- One local folder name in `stage-3a/trial3/JOBS.md` line 40 is replaced with `~/<data folder>`.
- `stage-1/hook-1.2/src/.git` (a one-commit test repo) is renamed `dot-git`, so git stores it as plain files.
