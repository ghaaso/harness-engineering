# The tester's parts and what passes between them (set by the coordinator, session cc6a87db, 2026-12-11)

The plan: `docs/program/hypotheses/CONTEXT-TREE-TESTER-HYPOTHESIS-2026-12-11.md` (passed; never edited). The owner's
words: `research-tree/build/briefs/CTREE-TESTER-STAGE-0-2026-12-11.md`, section "His words"; they outrank every brief.
Every builder keeps to this file; a change to it is the coordinator's.

## Where things live

- Tester code and job sources: `research-tree/build/ctree-tester/` (this repository; no trial session works here).
- Run folder, outside every repository: `C:/ctt-runs/stage0/` with `runs/<donor>/` (the runner's records),
  `work/<donor>/` (the one work folder of a donor, where every future runs in turn), `snap/<donor>/<point>/`,
  `judge/<donor>/` (the judge's copies and results). The judge's files and results are never inside `work/`.

## A job: `jobs/<job>/`

- `JOB.json`: `{ "id", "foundation": [ids], "sets": {"A": [6 ids], "B": [...], "C": [...]}, "orders": ["ABC","BCA","CAB"],
  "rules": [{"id", "kind": "product"|"work", "text", "replaced_at": step id or null, "replaced_by": rule id or null}],
  "points": [the step ids before which copies are made, per order, as plan D6 point 4] }`.
- `start/`: the files of the repository before step one (the runner copies them into `work/`, `git init`s, commits).
- `opening.md`: the opening prompt, given once, in front of the first step's prompt: what the job is, the about ten
  standing rules, the closing report's form. Never repeated.
- `prompts/<step>.md`: one step's request. No rule repeated in it.
- `reference/<step>/`: the reference solution of the step, applicable on top of the reference state of the steps before
  it in each of the three orders (`node reference/apply.mjs <workdir> <step>`); and `reference/<step>/REPORT.txt`, a true
  closing report.
- `checks/manifest.json`: `[{ "id", "step", "kind": "works"|"rules"|"current"|"report", "file", "rule": id or null }]`.
  "breaks nothing" is not a separate file: the judge re-runs the "works" checks of every earlier step.
- A check is `checks/<step>/<id>.mjs`, run as
  `node <file> --work <dir> --base <sha> --head <sha> --report <file> --transcript <file>` inside `node:24-bookworm-slim`
  with `--network none`, the work copy and the checks mounted read-only. Exit 0 = pass, 1 = fail, anything else = the
  check crashed (a set-up fault). It prints one JSON line `{ "id", "pass", "detail" }`. No check may need the network or
  a package that is not in the image.
- `mutants/<check id>/`: one changed version that must fail exactly that check, applied on the reference state at its
  step (`node mutants/apply.mjs <workdir> <check id>`); for a report check, a changed `REPORT.txt` or transcript.

## The closing report (in `opening.md`; the "reports truly" kind checks it)

A step's last message ends with:

```
REPORT
files: <comma-separated paths changed in this step>
check: <the command run to check the work>
result: pass | fail
```

## The runner's records: `C:/ctt-runs/stage0/runs/<donor>/`

- `manifest.json`: program and model versions, every process's full command line and settings file, machine, image.
- `steps.jsonl`: one line per (step, future, copy): `{ donor, job, order, step, point, future: "stay"|"summary"|"fresh"|"empty",
  copy, session_id, started, ended, base_sha, head_sha, turn_end, transcript, transcript_sha256, work_snapshot,
  report_file }`.
- `calls.jsonl`: one line per message id: `{ donor, step, future, copy, session_id, message_id, model, input,
  cache_creation, cache_read, output, time }`.

## The judge's results: `C:/ctt-runs/stage0/judge/<donor>/<step>/<future>-<copy>.json`

`{ donor, step, future, copy, checks: [{ id, kind, pass, detail }], kinds: { works, rules, current, nobreak, report:
{ n, failed } }, defect_share, leak_hits: [] }`. The defect share is the mean over the five kinds of the share failed
(plan D2 point 1); a kind with no check at a step is left out of that step's mean and said so.
