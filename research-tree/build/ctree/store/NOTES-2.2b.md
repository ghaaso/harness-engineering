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
