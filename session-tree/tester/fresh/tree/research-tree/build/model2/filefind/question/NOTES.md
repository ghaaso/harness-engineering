# mb-QUEST notes (2026-12-02)

Row `mb-QUEST.json` (plan row C10, question record parser). Read: OVERRIDES, the three skills, the common brief, the row,
LANDING-NOTES, INVENTORY row C10, PD P3 (lines 21-22, 108, 185-216) and the component table, DC sections 6 and 8 (the
question tiers, `errors.frames`). The row names no spec block and no learning file.

## Built (`research-tree/build/model2/filefind/question/`)

| file | what |
|---|---|
| `names.py` | `NameTable` (files and definition/window spans of one repository state; exact lookups by symbol, by qualified symbol, `span_at(path, line)`, `resolve_path`), `names_from_git(git_dir, commit, cfg, patch)` (state = commit with the patch applied, read through a temporary index; uses the span parser) |
| `frames.py` | `find_frames`: Python traceback and pytest short form, V8 (Node) frames -> {raw_path, path, line, func, in_repo} |
| `record.py` | `parse_question(text, names, *, time, kind=None, patch=None, delivered=())` -> `QuestionRecord{kind, text, named, time, delivered}`; `Named{kind: path/symbol/frame, token, paths, spans, line, func}`; `after_delivery`, `undelivered`; `detect_kind` |

Rules as built (PD P3): kind from the caller, else by pattern (diff headers -> change; a frame or a traceback header ->
error; else issue); `named` in text order, deduplicated: files (relative path exactly a file; absolute path: longest
`/`-suffix that is a file, never through site-packages, dist-packages or node_modules), identifiers that name symbols
(by last name component; a dotted chain also by its qualified name), frames in the repository with the span holding the
line. Frames outside are dropped, their line is not read again as words. Case-sensitive, exact, no model. A name not in
the table is never named. The time must be a UTC-aware datetime (no clock inside); a bad kind or table raises.

## Tests (`research-tree/build/model2/tests/question/`)

`test_question_records.py`: the eight questions of the stand-in fixture each give the expected record (expectations
worked by hand in comments from `standin_history.py` and the question texts); the frames equal the contract's own
`errors` rows for E1 and E2; the other cases (kind, outside frames, V8, a line outside every definition, delivered,
time, exact lookup, header for an absent file, determinism).

```
$ node research-tree/build/model2/tools/run-in-image.mjs C:/model-build/units/mb-QUEST -m pytest -q research-tree/build/model2/tests/question/test_question_records.py
.....................                                                    [100%]
21 passed in 1.24s
```
Invariants shown failing once on a broken copy, then restored (same file, 21 passed after):
outside-folder rule removed -> 1 failed; outside frames kept -> 3 failed; caller's kind ignored -> 4 failed;
delivered not de-duplicated -> 1 failed; header path taken without the table -> 1 failed; relative path taken without
the table -> 8 failed.

## Handed back (nothing decided; each is open in the designs and the specification)

1. **Trace forms per language** ("stack-trace forms per language", PD 202; "trace-frame resolution per language: not
   defined", INVENTORY C10). Written: Python (traceback, pytest short) and V8. Not written: Java, Go, Rust, C/C++, Ruby,
   PHP, .NET and others; their frames are plain text here. The parser offline serves Python/JS/TS only (mb-PARSE point 1).
2. **Resolving a frame's path** (absolute or machine-specific path to a repository file): built as the longest
   `/`-suffix that is a file; the "outside" folder names (site-packages, dist-packages, node_modules) are a list of mine
   and a one-name suffix such as `/usr/lib/x/main.py` against a root `main.py` resolves to the repository's file.
   Neither the rule nor the list is in the designs.
3. **A frame line in no definition span** (module-level code): the frame is named with the file and no span. The designs
   say "resolved to the span holding that line" and do not say what holds a module-level line (same gap as mb-PARSE
   point 3, DC 189).
4. **The state the names are looked up in**: DC says the patch is applied before asking, so the table is of commit plus
   patch; a file the patch deletes is gone, one it adds is in. How the replay driver (C01) hands that state over is not
   defined, so `names_from_git` stands in. It needs a `ParseConfig` (window size, token counter), which the designs do not
   fix.
5. **Where a change question's diff lives**: the record is {kind, text, named, time}; here a separate `patch` is read for
   names but not joined to `text` (a diff handed over as the text stays in it). Whether the reader sees the diff in
   `text` is open.
6. **Identifiers that are also common words** (a function called `get`, `run`, `parse`) are named whenever they appear,
   as "every identifier that matches the symbols table" says; the designs give no stop-list and none was added. A
   symbol with the same name in several files gives one entry with all its spans.
7. **Words not covered by the table-match rule**: module-style names (`calc.command`, `pkg/mod` without extension) and
   bare file names (`core.py`, no folder) are not mapped to files; "path-like token that matches the files table" is
   taken as an exact path.
8. **The few-percent kind check** ("wrong on more than a few percent of real prompts", PD 212) needs real prompts; only
   the eight fixture questions were run (all eight kinds right). The rule is not tested on real data.
9. Not built: the writing of records to storage, and a hook that sets the kind (the caller passes `kind`).

DONE
