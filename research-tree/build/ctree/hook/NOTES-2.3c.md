# Piece 2.3c: the job's three new check kinds, and arming the job's checks

Code: `hook/refuse.py` (the kinds, unit ct-check-kinds), `store/refusal.py` (acts in a session for J4's tests, same
unit). Tests in `ctree-counts:1`, network off, on hand-made repositories and acts only. Sources: **B** =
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
