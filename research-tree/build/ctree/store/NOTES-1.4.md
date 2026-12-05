# Piece 1.4: the store's read side over a hand-made file

Code: `store/` (`jsonl.py` the store, `__init__.py` the exports, `test_store.py`, `fixtures/small.jsonl`). Tests run in
`ctree-counts:1`, network off. Line references: **KS** = `04-knowledge-store/KNOWLEDGE-STORE-DESIGN-2026-11.md`, **A** =
`03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md`, **D** = the second design, **N11** = `lookup/NOTES-1.1a.md`.

## What each part does

- `load(path) -> [Entry]`: reads a JSON-lines file in 1.1a's own Entry fields (`id, kind, state, claim, body, places,
  body_only, handles [[kind, value]], trace [{path, hash, span}], not_when, superseded_by`). Blank lines are skipped.
  Any other bad line refuses the whole file with its number (a half-read store is a silent hole): bad JSON, not an
  object, a kind or state outside 1.1a's sets, an absolute or `..` place, a malformed handle or trace, an empty
  id or claim, a duplicate id, a `superseded_by` the file does not hold. If a line carries a `binding` key it must equal
  the computed mark (FORMAT.md's rule: refuse a line where they differ). Extra keys are ignored.
- `JsonlStore(entries)` / `JsonlStore.load(path)`: a `lookup.Store`. `count`, `at_place`, `with_handle`, `get` are exact
  dictionary reads (the same answers as `FakeStore`). `by_words` is the word index: an in-memory SQLite FTS5 table
  of the prose documents (an entry's claim plus its `prose` handles, as `FakeStore`), the words made by the interface's
  own tokeniser (`lookup.fake_store.words`, so the coverage contract is the same), document frequencies read from an
  `fts5vocab` table in `row` mode (KS 4.1 b), candidates found by `MATCH ... OR ...`. Coverage = summed IDF of the query
  words the entry holds over that of all query words, words the store lacks kept in the denominator at the largest IDF
  `ln(n+1)`; best first, ties by id, then the limit (KS 4.1 step 3: `ORDER BY ..., entry_id`). Identifiers and the
  other handles are exact keys, not words, and the body is not indexed.
- `is_binding(entry)`, `JsonlStore.binding_ids()`: the mark of S10 / D5 point 1: settled and kind in `ruling, decision,
  convention, do_not_apply, trap`. The lookup (1.1a `_binds`) still decides binding by route; this is the store's own
  count and the check on a stored mark. `counts()` gives numbers only (entries, binding, by state, by kind, handles by kind).
- `abstain(hits, theta_lead, theta_cand, mu)`: KS 4.1 step 4's score-free part (b coverage, c margin) over `by_words`
  output: `lead` / `candidate` / `miss`. A lead also needs a strong exact hit and a validated status (a, d): the caller's.

## Tunings and their starting values

| tuning | here | value |
|---|---|---|
| KS 4.2 abstention | `THETA_LEAD`, `THETA_CAND`, `MU` (coverage units) | 0.5, 0.3, 0.2 (design's starting values, unfrozen) |
| KS 4.1 output cap, one lead one candidate (A S8) | not here: delivery (1.1b / 1.2) | none set |
| depth of the word index | `by_words(text, limit)`: the caller's limit (1.1a uses 20) | none set |
| S3, S4, S5 (pull-only vs hook, when asked, speed) | no part of the read side: the lookup calls the store at every act (A S3, S4). The store is read once into memory and queried in-process (S5's resident process is 1.2's) | none |
| S6 keys | place path = `at_place` over `places`; reach is 1.1a's from the map; exact handles `ident, tmpl, frames, ctx, doc_ref, action` via `with_handle` | none |
| S10 marks | the seven states are Entry's; `open`, `cold`, `contested`, `stale`, `superseded` are read as stored, none is derived from use | none |

## Choices where the design is silent

1. *Prose documents* = claim plus `prose` handles, no body: coverage must equal `FakeStore`'s (the contract 1.1a fixed);
   KS weights columns (title 4, paraphrase 3, ...) only for BM25 order, which the interface does not ask for.
2. *FTS5 for candidates and df, Python for coverage*: the words an entry holds are kept as a set, so the coverage
   arithmetic is the contract's and not an FTS rank (KS 4.1: BM25 never a threshold).
3. *The trace is read as given*: `hash` is a git blob, `span` null or a stable id. 1.1a's check compares a file's blob
   exactly. See "not yet known".
4. *No write side*: the file is read once; nothing rewrites it.

## The hand-made store (`/Users/eash/ctree-build/trial/store.jsonl`, loaded once after the build; counts only)

33 entries, all loaded with no refusal. Binding 15 (settled and a binding kind: 12 rulings, 2 conventions, 1 decision).
States: settled 31, open 2. Kinds: ruling 12, fact 10, finding 6, convention 2, open_question 2, decision 1. Handles
278: ident 149, prose 85, action 28, ctx 9, doc_ref 5, tmpl 2. Places 66 (47 files, 19 folders ending in `/`).

## Not yet known

- `trial/FORMAT.md` (written 16:08) describes an older form (`entry_id`, `rests_on`, `keys`, `reach`, `act_check`); the
  `store.jsonl` there (16:17) is in 1.1a's Entry fields, which is what this reads. FORMAT.md was not changed when 1.4 landed.
  `act_check` and `reach` globs are not in the Entry fields and are not read.
- Trace hashes are whole-file blobs, and 1.1a's check labels `stale:<path>` when a blob differs at all. Files that change
  at every step (`STATE.md`, `PLAN.md`) will mark any non-ruling entry resting on them stale, so it stops binding. FORMAT.md's
  choice 2 (a changed blob alone does not make it stale; the span's hash does) is not expressible in `Trace`: for 1.1a or 1.5.
- Ranking beyond coverage (BM25 order, column weights) and any threshold calibration (KS 4.2 leave-one-handle-out)
  are not built: 33 entries is too few to say anything about the thresholds.
- Load time and memory on a large store (the whole file is read into memory); nothing was measured past 33 entries.
- Nothing was run against a real map and the real file together; the lookup test uses a hand-made repository.


DONE 2026-12-05T11:20:46Z
