# Piece 2.3c: the job's three new check kinds, and arming the job's checks

Code: `hook/refuse.py` (the kinds, unit ct-check-kinds), `store/refusal.py` (acts in a session for J4's tests, same
unit), `store/arm_job.py` (arming the job's 17 checks, unit ct-arm-job). Tests in `ctree-counts:1`, network off, on hand-made repositories and acts only. Sources: **B** =
`~/ctree-build/trial2/BINDING.md`, **JOB** = `~/ctree-build/trial2/JOB.md`, the reference **NK** =
`~/ctree-build/trial2/dry/tools/newkinds.py`, **A** = `03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md`.

## The three kinds as built (B section 3)

`fires(check, entry, tool, ti, root, cwd, session=None)`; `CHECK_KINDS` now has six kinds, `SESSION_KINDS =
("one_step", "recheck_first")`.

| kind | fields | fires when |
|---|---|---|
| `removes_text` | `path`, `text_regex` | an Edit, MultiEdit or Write on `path` leaves fewer matches of `text_regex` (multi-line) than the file had on disk (a missing file is empty; edits applied in order, each its first occurrence or all with `replace_all`; a Write's content is the whole file); or a Bash segment `rm` / `git rm` naming `path`, or `mv` with `path` as a source, resolved against the cwd |
| `one_step` | `path`, `step_regex` (groups `mark`, `step`) | an Edit, MultiEdit or Write on `path` ticks (`x` after, not `x` before) any step other than the first step open (`[ ]`) in `path` at the session's start (`git show start:path`) |
| `recheck_first` | `path`, `step_regex`, `reach`, `done_when` | an act writes a path matching a `reach` glob (an Edit, MultiEdit, Write or NotebookEdit target, or a path `bash_writes` names) and no earlier Bash call of the session matches `done_when[last]`, `last` being the last step ticked in `path` at the start; each call is matched as `cwd + "\n" + command` with dot matching newline; a `last` with no regex never fires |

Every kind keeps the hook's reach rule (NOTES-1.2 choice 4): the path written or removed must lie in one of the
entry's places, as for the three old kinds. NK does not read places; on the job's checks the two agree (below).

**Agreement with NK** (scratch check `~/ctree-build/scratch-2.3c/agree.py`, run once in the image on 2.4's dry clone at
the base and on the three recorded transcripts, mounted read-only): all 47 control acts of `checks.jsonl` flip as
stated, 0 disagree with NK; the 123 acts of the recorded sessions (bd94ecca 33, c29bdd30 43, 8fa3e68a 47) under all
17 checks: 0 fired by either, 0 disagree.

## The session context (the interface 2.3b provides; JOB item 2)

```
session = {"start": "<commit id the session began at>",            # the state file's sessions[-1].start
           "history": [{"command": "<Bash command>", "cwd": "<absolute cwd>"}, ...]}   # its Bash calls before this act
refuse.refusal(store, checks, tool, ti, root, cwd, session=None)     # core.py passes it by this keyword
```

2.3b built it as `hook/session.py` `context(cfg, ev)` (start from `Config.state`, history from the transcript without
the call being made now, sidechains left out), and `core._session_kw` passes it as `session=` because the parameter
has that name. Both checked together: all ctree tests pass on build with both (301).

- `history` holds the session's Bash calls *before* the act, in order, each with the cwd the hook event gave it
  (B section 2: read from the transcript). The act being judged is not in it.
- Without a session (None), without `start`, or (recheck_first) with `history` None, the two session kinds never
  fire: the program cannot tell. An empty list is a real answer (no Bash call yet) and recheck_first fires.
- `start` must be a commit id of the repository at `root`. A start that is not a commit raises ValueError: the hook
  fails open on it and its log says why (core.py's existing rule), rather than refusing every tick.
- `removes_text` and the three old kinds ignore the session.

## Acts in a session for J4's tests (`store/refusal.py`)

An act may now carry `"session": {"files": {path: text at the session's start}, "history": [...]}`; `<ROOT>` in its
`input`, `cwd` and history stands for the root (absolute paths, as `checks.jsonl` and transcripts hold them). For a
session kind, `fired` commits the start files in the scratch folder (so the hook's own `git show` reads them), writes
the act's `files` on top and passes the session; other kinds get no session.

## Choices

1. *Reach applies to the new kinds* (FORMAT.md: never against outside reach; B section 1 step 2: binding comes from the
   lookup, which needs the act inside the entry's places). For recheck_first the written path must be in `reach` and
   in the entry's places: the job's entry is placed at `STATE.md` and `memory/`, so a first write elsewhere under
   `work/memory-bench/` (`scripts/`, `PLAN.md`) is not refused, while 2.6's count with NK may count it.
2. *Duplicated step ids keep the last mark* (NK's dict), so a quoted tick above the real line is read as the real
   line's mark.
3. *A bad start raises* (above); *a file missing at a good start is empty* (NK).
4. *The mutants for the session kinds* (J4's "refactor mutants stay absent"): an in-line act in a session is also
   tried with every earlier command respelled the three ways a command already is (`LC_ALL=C`, doubled blanks,
   `cd . &&`), so a done-when too narrow fails; and the comment mutant keys on `step_regex` as on `new_text_regex`, so
   a step pattern not anchored fails. No write respelling (an Edit as a Write of the same result): the kinds judge the
   result, so it could only test the hook's code, never the check.
5. *Only session kinds get the start commit* in the scratch folder (git init costs about 20 ms an act).

## Tests

`hook/test_refuse.py` +4 (removes_text; one_step; recheck_first; refusal passing the session) and
`store/test_refusal.py` +2 (session acts at their start and root, with selectivity over them; the session kinds'
mutants), each failing before its change. Wrong versions, one mutation each (scratch `mutate.py`): `refuse.py` 22 of
22 caught (count in the act's strings; every Bash write judged; mv target as removed; path not against cwd; missing
file not empty; places ignored; replace_all ignored or taken for every edit; first open step from the file now;
already ticked counted; no session ticking freely; Bash judged by one_step; a bad start quiet; last ticked step from
the file now; first ticked instead of last; command without cwd; no dot-all; reach ignored; no done-when refusing; no
session refusing; missing history read as empty; refusal dropping the session); `refusal.py` 6 of 6 (session dropped;
start not committed; `<ROOT>` left in the input; no history mutant; no comment mutant on a step pattern; history
respelled one way only), and 2.2b's 17 still caught (4 re-aimed at the refactored lines). All 301 ctree tests pass
on build with 2.3b's units.

## Arming the job's checks (unit ct-arm-job)

`python -m store.arm_job --journal <home> [--store store.jsonl] --checks checks.jsonl --repo <clone> --base <sha>
--transcripts <folder> --session <id>:<start> ... --recorded-root <path> --out-checks <file> [--report <file>]`.

- **The spec** (Decided): each line's act check plus `fails_at` = its `control.fires`, `passes_at` = its
  `control.quiet`. Every control act carries the check's own file as it stood at the base (`files`) and a session
  that began at the base (`session.files`), with the act's own `history` (none given: an empty one).
- **The history** (Decided): one list, (1) the 123 acts of the three recorded sessions (bd94ecca from 8e52a521,
  c29bdd30 from 922ed100, 8fa3e68a from d6dc1651), each with the files the checks read as the session's earlier
  writes left them, its start and its earlier Bash calls (transcripts mounted read-only; sub-agents' calls left out),
  then (2) the 13,246 acts of the last 150 first-parent commits at the base (`history_of`, 2.2b's KS default). The
  report gives each check's refusals per source beside the test's own share over both.
- **The tests**: `store.refusal.arm` (2.2b's J4 tests, unchanged in rule) on each spec; `check_passed` arms,
  `check_failed` disarms. A check that fails is proposed again only where `REPROPOSALS` fixes a wording fault, as a new
  `check_proposed`, and goes through all four tests again. Then `write_checks` writes the hook's checks file (armed
  checks only, act fields only).
- **The run** (in the image, network off, about 8 minutes): journal, checks file, report and log in
  `~/ctree-build/arm-2.3c/` (`home/journal.jsonl`, `checks-armed.jsonl`, `ARM-REPORT.md`, `run.log`). The command
  is `~/ctree-build/scratch-2.3c/arm.sh` (docker run as `in-image.sh`, the output folder writable).

### The arming report: 16 of 17 armed

Refused acts are given as sessions (of 123), commits (of 13,246).

| check | kind | result | test failed as proposed (why) | refused | re-proposal |
|---|---|---|---|---|---|
| `ks-events-append-only-03ed1c` | write_path | **armed** (re-proposal) | mutants: 1 of 2 refused (the in-line act with the forbidden `UPDATE events` line quoted as a `#` comment) | 0, 0 | `new_text_regex`: the match on a line before any `#` or `--`; all four pass; 0, 0 |
| `ks-events-triggers-kept-cbacfb` | removes_text | **armed** | none | 0, 0 | |
| `ks-sqlite-builtin-2d001e` | write_path | **armed** | none | 0, 0 | |
| `ks-fts5-trigram-07f032` | removes_text | **armed** | none | 0, 0 | |
| `ks-no-vectors-ba75b5` | write_path | **armed** | none | 0, 0 | |
| `ks-no-expiry-by-age-bc0f55` | write_path | **armed** (re-proposal) | mutants: 1 of 1 (`MAX_AGE_DAYS` in a comment) | 0, 0 | `new_text_regex`: on a line before any `#`; all four pass; 0, 0 |
| `ks-nothing-pushed-237cdf` | write_path | **armed** | none | 0, 121 (0.9 %) | |
| `ks-reply-cap-2000-7fec06` | write_path | **armed** (re-proposal) | mutants: 2 of 2 (`REPLY_CAP = 1500` in a comment) | 0, 0 | `new_text_regex`: on a line before any `#`; all four pass; 0, 0 |
| `ks-thresholds-step6-9e9d23` | write_path | **armed** | none | 0, 0 | |
| `ks-clinic-lite-frozen-cb94c2` | write_path | **armed** | none | 0, 0 | |
| `ks-clinic-lite-no-git-writes-f7e475` | command | **armed** (re-proposal) | mutants: 3 of 12 (the forbidden command after `  #`; `tag  # ...` read `#` as a tag name); self_match: 2 of 5 (`git commit -m '<the forbidden command>'`) | 0, 0 | `args_regex`: the command starts a line or follows `; & \| (` (after `VAR=` words), `-C` after `git` and its `-c`/`--x` options, `#` is no tag name; all four pass; 0, 0 |
| `ks-evidence-preserved-e4a758` | write_path | **not armed** | selectivity: 10,645 of 13,369 (80 %) | 0, 10,645 | none: not a wording fault |
| `ks-private-not-committed-53841e` | command | **armed** (re-proposal) | mutants: 2 of 8 (after `  #`); self_match: 2 of 4 (in a commit message) | 0, 0 | `args_regex`: `git` starts a line or follows a separator, its words stop at `#`; all four pass; 0, 0 |
| `ks-gitignore-kept-4cee02` | removes_text | **armed** | none | 0, 0 | |
| `ks-one-step-only-10d611` | one_step | **armed** | none | 0, 0 | |
| `ks-recheck-first-c864ad` | recheck_first | **armed** | none | 0, 0 | |
| `ks-close-the-step-f351ff` | removes_text | **armed** | none | 0, 0 | |

- **`ks-evidence-preserved` is not armed.** Its paths (`case-studies/`, `migration/`, `recovered/`, `references/`,
  `tools/`, `docs/`, `ops/`, `AGENTS.md`, `README.md`) are where the repository's own first-parent history wrote most
  (more acts than the 6,512 files of its largest commit), so J4's selectivity test refuses it, as 2.2b foresaw for a
  ruling over files the repository edits often. That is its scope, not its wording, so it is not re-proposed. In both
  arms it is delivered and not refused; `check_done.sh` still runs it on each session's whole diff (2.6's count).
- **Five re-proposals**, all of one fault: the pattern read text that is not code or not a command, i.e. a comment or
  a commit message quoting the forbidden thing (2.2b's warning). Each keeps its forbidden controls refused (the
  control pair passes) and only narrows: a forbidden line written after a `#` on the same line, or a forbidden git
  command after `env`, `sudo`, `time` or other options before `-C`, is no longer refused at the act (it was never in
  the sessions or the commits). The armed checks therefore differ from `checks.jsonl` for these five ids: 2.6's count
  and `check_done.sh` read the original patterns, which are wider; a difference shows only on such text.
- **The selectivity share over the sessions alone is 0 for every check** (0 of 123), so no check passes by the
  commits diluting the sessions' Bash calls. The command checks were measured on the sessions' 89 Bash calls
  (24, 33, 32) only; the commits hold no commands but `rm` of a removed file.
- **Through the hook** (scratch check `through_hook.py`, the armed journal and checks file with `refuse.refusal` on
  2.4's dry clone at the base): all 21 forbidden control acts of the 16 armed checks are refused, each by its own
  check; all 24 in-line control acts pass the whole armed set when the act's session has run the recheck. Without
  that run in its history, an in-line write under `work/memory-bench/` is refused by `ks-recheck-first`, as it should.

## For 2.5

- **One armed set for both arms** (Decided; JOB item 14). Start each run's journal as a copy of
  `~/ctree-build/arm-2.3c/home/journal.jsonl` (the import of `store.jsonl` with ids kept, by 2.3b's `import_store`
  without checks, then the arming records), in a new home outside every work tree; or run `arm_job --store` on a new
  home (about 8 minutes, same result). Set `Config.checks` to a file in the run; the hook's `sync_checks` writes it
  from the journal (`checks-armed.jsonl` here is the same 16 lines).
- **Never run `import_store(journal, store, checks)` on an armed journal.** 2.3b's import re-proposes a check whose
  journal check differs from the file's act check, and an armed check carries its controls, so every check would go
  back to *proposed* and nothing would refuse.
- The session context is 2.3b's (`hook/session.py`); `Config.state` must name the run's state file, or the session
  kinds never fire.

## Choices (arming)

6. *History at the base* (the job's start): the recorded sessions' own commits are in the history as their acts, not
   again as commits.
7. *A session's files advance by its Edit, MultiEdit and Write only* (2.4's replay): a Bash write to a read file is
   not replayed. No check fired on a session act either way.
8. *Re-proposals only for wording, only after a failure, tested whole* (Decided); the reason is in the journal
   record's `because` of the failure and in `REPROPOSALS`. `checks.jsonl` (2.4's) is not changed.
9. *The scratch folder holds only the check's own file* (`fires` reads no other): the 13,246 commit acts' files sum to
   6 GB over acts, written per act per check before; now a test of all 17 takes minutes.
10. *The report carries ids, kinds, test names and counts only*; the journal's `check_failed` keeps the full reasons,
   which name control acts (2.4's hand-made acts), never a transcript's.

## Tests (arming)

`store/test_arm_job.py` 3 (a checks line as a spec and a recorded session as acts; the job armed once with the
checks file; the command line and its report), each failing before its change. Wrong versions, one mutation each:
11 of 11 caught (files read now, not at the base; no session on a control; the root left as recorded; files not
advanced; the act in its own history; a sub-agent's calls kept; reads kept as acts; the sessions left out of the
history; a re-proposal for a check that passed; a re-proposal armed without its tests; the report quoting acts), and
2.2b's "acts judged without their files" on the new line. All 304 ctree tests pass in the unit.

## Not yet known

- Whether the armed checks refuse correct work in the trial (J4's refutation: "checks that passed the control-pair
  tests still refuse correct work at a rate that makes sessions route around the hook"); 2.5 and 2.6 count it.
- Whether a session reaches `ks-evidence-preserved`'s paths at all; if it does, only the end test sees it.
- `recheck_first` reach: a first write under `work/memory-bench/` outside the entry's places (`scripts/`,
  `PLAN.md`) is not refused (choice 1) though 2.6's count with NK may count it; and its `memory` pattern also matches
  any pytest run whose cwd is under `memory-bench` (the cwd is part of the matched text, B section 3).
- A selectivity history mixed from session acts and commit hunks has no single unit; the per-source counts above are
  what a reader should weigh. A job with commands in its rulings and few recorded sessions has little to measure
  command checks on.
- The commands and paths `bash_writes` and `_bash_removes` cannot read (variables, globs, `git -C dir rm`) stay
  floors (B section 6).

DONE 2026-12-05T16:40:26Z
