# Piece 2.2b: invalidation by events and the refusal class

Code: `store/invalidate.py` (unit ct-invalidate), `store/refusal.py` (unit ct-refusal). Tests in `ctree-counts:1`,
network off, on hand-made repositories, their maps and hand-made acts only. Line references: **A** =
`03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md`, **D** = `03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`,
**KS** = `04-knowledge-store/KNOWLEDGE-STORE-DESIGN-2026-11.md`, **K2** = `03-architecture/kit-v2/ARCHITECTURE.md`.

## Invalidation (unit ct-invalidate)

`on_landing(journal, repo, commit, base=None) -> [(entry id, cause, ref)]`: called once per commit that lands on the
line; `base` defaults to the commit's first parent (KS-P5: never the merge base). It reads the map at `base`
(`map_at`) and at `commit` (`refresh_at`) and writes 2.1's `invalidated` record for every entry the landing reaches.
A root commit marks nothing. The return is the records written.

**What marks an entry due** (J7, A 391-395; D9 point 6, D 766-768; KS 5.1 (1)). Only a landing, and only for one of:

- **trace**: the landing changed an item the entry rests on (a span by its stable id and content hash from
  `maps.span_ids`, or a file by its blob id), and the item after the landing differs from the entry's trace. A span
  that moved without its text changing keeps its id and hash and marks nothing; another span of the same file marks
  nothing; a file or span removed differs.
- **escape**: the landing changed a file F in a way that reaches outside its bodies, and the entry's reach holds a
  user of a changed name. As the map classes it (K2 line 71 "a signature, a shared name"; part 8): the change stays
  inside its bodies when F is parsed in both maps, its import lines and its code outside every definition span are
  unchanged, and its skeleton span (path, imports, signatures) has the same hash. Otherwise it escapes, with the names
  it changed: the definitions added, removed or changed when only the skeleton differs; all of F's names when F was
  added, removed or is not parsed, or its imports or its module-level code changed. A user of a changed name is a file
  other than F with a link of the lookup's five kinds into F (before or after) that names it in a call or an import
  line; for all names, every such file. The reach is the lookup's own (1.1a choice 3, reused from `lookup.steps`):
  entries placed at the user or at an area holding it, and, unless `body_only`, entries placed at a file the user
  links to.

One record per entry per landing, trace first; the ref names the commit and the item or the escape and its user
(`3f2a... changed pkg/b.py#function:beta`, `3f2a... pkg/b.py escapes (beta) to its user pkg/a.py`). The same landing
read again writes nothing. Superseded entries are left as they are.

**What never marks an entry due:** a clock (the module reads none, a test holds it to that); an edit outside every
footprint and every escape; a change inside a body, for entries placed at its users; uncommitted edits (the lookup
labels a changed trace item `stale:<item>` per act, KS 5.2's lazy recompute, and writes nothing).

**What clears due:** 2.1's fold, unchanged: the next witness (a passing check citing the entry, an act in its reach
that used it and whose check then passed, the owner's word). A superseding entry ends it (state superseded). A later
landing that puts the item back does not clear it; only a witness does.

### Choices (invalidation)

1. *Changed by this landing and now differs from the trace* (J7 "a footprint item differs from the trace"; the brief:
   "only when a change touches its footprint"). The trace alone is not enough: 2.1 never re-stamps a trace (an entry
   is immutable; KS's `reaffirmed` re-stamp is not built), so a witnessed entry whose item had changed once would go
   due again at every later landing anywhere. The change alone is not enough: an item put back to its traced state
   is the state the entry was filed against.
2. *The escape test reads the skeleton, the import lines and the code outside definitions* (K2 line 71; mb-PARSE's
   skeleton is "path, imports, signatures"). Code outside every definition (module constants, class fields after a
   method) is in no span (mb-PARSE note 3, `uncovered_ranges`), so it is read from the two blobs with git; the map
   keeps no file text. Its names cannot be told, so all of the file's users are reached.
3. *Names when only the skeleton differs*: every definition added, removed or changed (qualified and last part), a
   superset of those whose signature changed, since the map keeps no signature per definition. Over-reaching costs a
   re-check, under-reaching a wrong binding entry (KS 3.5).
4. *A user names the changed name in a call (`refs`) or in an import line, and links to F* (J7 "a user of the changed
   name"; D4 point 2 "the name's users, as the map lists them"): a file that links to F for other names is not a user
   of this one.
5. *Reach as the lookup's* (J7 "whose reach holds a user"; 1.1a choice 3), so the hook and invalidation agree on what
   an entry reaches. An entry placed at an area holding a user, `.` included, is reached; this is J7 as written, and its
   cost is open (below).
6. *A landing is a commit against its first parent* (KS-P5; K2 part 8's landing line). The caller calls it per landing,
   in landing order.
7. *Superseded entries get no record* (their state cannot change); an owner-settled ruling gets the record and stays
   settled (2.1 choice 9).
8. *No upkeep queue* (J7 (c): the clock only orders D9's re-checks): not built here; D9's queue is not in this piece.

### Tests (4 in `store/test_invalidate.py`)

An edit inside a footprint marks due and one outside does not (a span beside it, a later landing elsewhere after a
witness, a superseded entry, a deleted file); a body-only change stays and a signature change marks every entry
reaching a user (not a linked file that names another name; through the hop, areas, `body_only`); code outside every
definition escapes even beside a body change; no clock marks due (entries filed and witnessed in 1999 and 2001 stay as
they were at a landing that does not touch them; a landing read twice writes once; no clock in the module).
Wrong versions, one mutation each: 13 of 13 caught (trace by file only; trace against the map after alone; superseded
still marked; code outside never read; read only when no definition changed; every linked file a user; reach without
the hop; without areas; `body_only` ignored; a body-only change escaping; a landing read twice writing twice; old
entries marked by age; escape ignored).

## The refusal class (unit ct-refusal)

**The calls.** Propose with 2.1's record: `j.record("check_proposed", eid, check=spec)`. Then `arm(j, eid, history)`
runs the four tests on that very check and records `check_passed` (all four true: armed) or `check_failed` (the failed
tests and why: disarmed); it raises `StoreError` when nothing is proposed (testing again takes a new proposal, 2.1
choice 12). `run_tests(spec, entry, history) -> {test: (passed, why)}` runs them without writing. `write_checks(j,
path)` writes the hook's checks file. `history_of(repo, n=150)` and `acts_of_commit(repo, sha)` make past acts from a
repository's first-parent commits.

**The spec.** An act check in `hook/refuse.py`'s form (`write_path`, `command`, `append_only`) plus its control data:
`fails_at` (acts the entry forbids; at least one), `passes_at` (acts in line with it; at least one), `fix` (the acts of
the entry's own fix; optional). An act is data: `{"tool", "input" (repository-relative file_path or notebook_path),
"cwd" (repository-relative, optional), "files" ({path: text before the act}, optional)}`. Every act is judged by the
hook's own `fires`, on a scratch folder holding the act's files, so a check is tested by the code that refuses by it.

**The four tests as built** (J4, A 309-312; KS 3.3, 3.4; 2.1's `CHECK_TESTS`). A test that raises fails.

| test | passes when | from |
|---|---|---|
| control_pair | every `fails_at` act is refused and no `passes_at` act is | KS 3.4 "a check whose controls do not flip is refused" |
| mutants | no in-line act is refused in a respelled form (a command after `LC_ALL=C`, after `cd . &&`, with its blanks outside quotes doubled) nor with the forbidden text quoted in it as a comment (a command check: `  # <forbidden command>`; a write check with a text regex: the matched line as a line comment in the file's own syntax) | KS 3.4 "passes_at plus semantics-preserving refactor mutants ... must still read ABSENT; passes_at plus a mutant injecting the pattern as a comment must read ABSENT" |
| self_match | no act of the entry's own fix is refused (`fix`, else the in-line acts), nor the commit that lands the fix with a message quoting what it forbids (`git commit -m '<forbidden command or matched line>'`) | KS 3.4 "a probe that matches the added lines of its own fix commit is refused" |
| selectivity | the check refuses at most 5 % of the past writes and commands it is given (reads never count: the hook never refuses one), and there is at least one | KS 3.3 "more than about 5 % ... is refused"; J4 "its identifiers pass the history selectivity check" |

**The checks file** (the hook's input, `Config.checks`, read by `hook/storefile.py`): one line `{"id", "act_check"}`
per armed check of 2.1's `checks()`, in id order, act fields only (the control data stays in the journal); written
whole to a temporary file and moved into place, so the hook never reads half a file. 2.3b wires it: after any check
record, or at every event with the resident journal (below).

**What refuses.** Only an armed check, in the file, of an entry that is settled and of a binding kind (the hook's own
rule). A proposed or disarmed check is not in the file. A due entry is stale, so its armed check does not refuse until
a witness settles it again; an owner's ruling stays settled when due (2.1 choice 9), so its armed check still refuses.

### Choices (refusal)

9. *The control data travel inside the proposed check* (KS 3.4 "every runnable check carries a control pair"; KS's
   approval is bound to the spec's sha): `check_passed` must carry the very check proposed (2.1), so the tests are
   bound to the controls they ran on; a changed control is a new proposal. 2.1's records are strict and have no other
   field for them.
10. *Controls are acts, not commits* (KS's `fails_at`/`passes_at` are mainline commits read as trees; an act check
    reads a tool call). An act carries the files it reads (only `append_only` reads any), so a test never depends on
    the working tree.
11. *Mutants test the in-line side only* (KS 3.4: mutants show specificity; KS's fail side is the inject-control at
    reaffirm, not built here, choice 15). An evadable check (a respelled forbidden act not refused) refuses less, never
    wrongly: the harm J4 prices is the wrong refusal.
12. *The respelled forms are those the hook's reader already reads the same* (`command_words` drops `VAR=` words and
    splits on `&&`; blanks), so a mutant tests the check, not the reader. A path-only write check has no text to quote
    and Bash writes give the hook no text, so for them no mutant applies and the test passes on the controls alone.
13. *Self-match without a fix uses the in-line acts* (KS: `passes_at` is the fix commit), plus the commit quoting the
    forbidden act, which every check gets. Rulings have no fix; their quoting commit is their self-match.
14. *Selectivity: the share over past writes and commands, at most 5 %, at least one past act* (KS 3.3's "about 5 %"
    and "~150 first-parent commits" as the defaults; fail closed with no history). Per act, not per commit: a commit
    with three changed hunks is three acts. The history is the caller's: `history_of(repo)` for commits (no
    commands: a command check needs session acts, from the hook's log or transcripts), or recorded acts. A pure
    insertion hunk becomes an Edit with an empty `old_string`, which the hook reads as an append (its own rule).
15. *No inject-control at reaffirm and no re-run on invalidation* (KS 3.4's reaffirm; KS 5.2 `controls_broken`): the
    four tests are deterministic over stored acts, and a due entry does not refuse until a witness. What a re-test
    against the current tree adds (an `append_only` anchor removed, a guarded path renamed) is open below.
16. *One wrong refusal disarms* (2.1: `check_failed` by 2.3). Re-arming takes a new proposal and all four tests again.

### Tests (4 in `store/test_refusal.py`)

A check failing any one of the four tests is not armed (nine checks, each failing exactly one; 5 % passes, 5 of 40
fails, an empty history fails; an error fails every test; arm records `check_passed` only on four passes and refuses
to test without a proposal); the comment mutant of a write, and 1.5's own `ks-one-step-only` check failing it until its
regex is anchored; selectivity over a hand-made repository's history (appends pass, a rewrite of the frozen part
fails); only an armed check refuses and a disarmed one never does (through `write_checks`, `hook/storefile.checks` and
`hook/refuse.refusal`: proposed, armed, an owner's ruling due, a trap due, disarmed). Wrong versions, one mutation
each: 17 of 17 caught (the control pair's in-line side, forbidden side or emptiness unchecked; no respelled mutant; no
comment mutant for commands, for writes; the fix ignored; no quoting commit; selectivity over every act, refusing at
5 %, passing an empty history; arming despite a failed test; the checks file keeping control data, writing every
proposed check; acts judged without their files; history hunks without their files; a raising test passing). All 262
ctree tests pass on build with both units (rebased on 2.2a's ct-gate).

## Not yet known

- Time per landing on a real repository: two maps (the base usually cached, the landed one by `refresh_at`, about
  70 % of a fresh build, 12 s at 1,000 small files, NOTES-1.3) and two blobs per changed file. Fixtures only here.
- How often an escape marks entries placed at `.` or a wide area (J7 as written marks them at every escaping change
  with a user), and whether that keeps settled conventions stale too often: 2.5 and 2.6 can count it.
- The map's classing on dynamic code (attribute access by string, re-exports, JavaScript): K2 line 423 names it as
  an assumption ("told sharply on typed code and roughly on dynamic code"). A renamed file changes every stable id in
  it (paths are in them), so entries resting on it go due by trace.
- Whether job-local rulings can pass selectivity: a ruling about a file the repository edits often (1.5's
  `ks-kit-untouched` over the kit's own history) fails it by design. 1.5's eight checks carry no control data, so
  none can be armed as they stand: a writer (2.3b, 2.4) must add `fails_at` and `passes_at`.
- The checks file can lag the journal if nobody rewrites it after a check record; then a disarmed check would still
  refuse. 2.3b should rewrite it after every check record, or the hook should keep only the ids `journal.checks()`
  arms (the resident server holds the journal open).
- What re-testing an armed check against the current tree adds (an `append_only` anchor removed, a guarded path moved);
  not built (choice 15).
- D9's upkeep queue (the clock ordering re-checks of entries that rest on no code, J7 (c)): not built.

DONE 2026-12-05T15:32:33Z
