# mb-STORES notes (the six stores, plan rows C03 to C08; spec block M1 for the link kinds)

Kept in this folder (one of this unit's own paths), not at the copy's root, for the reason mb-FIX and mb-REPLAY give
(mb-ENV's root `NOTES.md` would collide at landing). Written as the work went; the last line is written last.

## Read before code (2026-12-02)

OVERRIDES.md; the three skills (reference text only); the common brief; the row `mb-STORES.json`; the owner's words
as the brief points to them; spec "Names used here", "Shortfalls", M1 in full; PD P2 (lines 165-195) and its
"Answer in short"; INVENTORY rows C03 to C08, C14, C39; LANDING-NOTES; mb-PARSE and mb-REPLAY notes and code
(`spans.py`, `driver.py`, `inputs.py`); `u4lib.py` (`is_test`, `core`, `stem`) and `d4lib.py` (the weights in `W`).
Copy `C:/model-build/units/mb-STORES`, branch `mb/u/mb-STORES`, cut from `mb/land` at aa624cf4. Tests run through
`tools/run-in-image.mjs` (kit-queue lane, `docker run --network none`, image `d2-embed-gpu:4`, as the row says).

## What was built (`research-tree/build/model2/filefind/stores/`)

| file | row | what |
|---|---|---|
| `build.py` | C03, C06 | `build_store(path, replay, parse_cfg)`: one SQLite file from a `Replay` (mb-REPLAY) and a `ParseConfig` (mb-PARSE); one transaction, rows inserted in sorted order, refuses an existing file, removes the file on failure. Tables `files, spans, symbols, refs, imports, import_units, edges, commits, parents, touches` and the FTS5 table `words`. `open_store` (read-only), `dump_rows` (every row as sorted JSON: the comparison form) |
| `words.py` | C04 | FTS5 over path words, symbol words, body words (identifiers split), `search(con, question, limit, columns, weights)` ranked by FTS5's `bm25()`, `doc_freq` |
| `vectors.py` | C05, C08 | `VectorStore`: a float16 matrix (`<name>.npy`) with its ids (`<name>.ids.json`), exact dot product in float32, `topk` (ties by id). One class for span vectors and commit-message vectors; the encoder is a later unit |
| `changes.py` | C06 | views at the question's moment over the stored facts: `events`, `file_events`, `change_counts`, `joint_pairs` (per start file and partner: events, sum of 1/n, canonical kernel) |
| `links.py`, `imports.py` | C07 | the twelve link kinds of M1; `neighbors(con, path, kind)`; import resolution by name for Python, JavaScript, TypeScript |
| `text.py` | C04, C07 | identifier splitting; `is_test`, `stem`, `core` copied from `u4lib.py` |

Stored: five link kinds, each once with its direction (src to dst): `import`, `name_unresolved`, `use`, `test_import`,
`test_name`; the ten directed kinds are these read `_out` or `_in`. Derived when asked, never stored: `folder_sibling`
(same folder, symmetric) and `joint_change` (symmetric, weighted by the moment: the canonical kernel; D 4.3, PD 189-190:
"never a stored pair table"). Nothing stored is a count, a pair or an age.

## Tests (65; as printed, each through the lane, network off, `d2-embed-gpu:4`, exit 0)

```
test_cut_equals_full.py:        11 passed in 2.46s
test_word_index_recount.py:     34 passed, 1 warning in 1.56s   (the warning: numpy's overflow cast in the test that a value outside float16 raises)
test_link_kinds.py:             20 passed in 0.97s
```
- `test_cut_equals_full`: for all 8 stand-in questions, `dump_rows` of the store from a cut clone equals that from the
  full clone, the commit count equals the hand count of mb-REPLAY's test, the planted token is in no row, every kind of
  row is present, the query answers equal; the first commit's store worked by hand (C2/1: 8 touches, 1 event of size 8).
- `test_word_index_recount`: the splitting rule by hand (11 cases); BM25 worked by hand on three documents (0.5733757;
  the 1e-6 floor); `search` against a brute-force recount from the formula (8 questions, column filters, column
  weights, to 1e-9 relative, own regex splitter); `doc_freq`; change counts and joint pairs against a loop over the replay
  (4 questions); the bulk event of 51 paths; vectors by hand (dot products 4, 1.25, 1; float16 rounding of 1/3).
- `test_link_kinds`: every kind against a hand-worked tree (comments give the work): import (Python absolute, relative,
  package, source root, JS and TS specifiers, ambiguous, none), name matched but unresolved (calls and imports), use,
  test by import, test by name, folder sibling, joint change (rename once, merge not an event, clock skew clamped,
  kernel 0.25 + 1/12).
- Invariants shown failing on a broken copy (one mutation each, same image, then restored; 65 tests run, the
  count of failures):
  age from the wall clock instead of `asked_at` 13 failed; word index without symbol words 8; query AND instead of OR 5;
  events including merges 3; ambiguous import also an import edge 3; `use` for two files instead of one 2; test by name
  ignoring the core name 1; age allowed below zero 1.

## Handed back (nothing decided; each is open in the designs and the specification, with its facts)

1. **A merge in the change facts.** Stored lossless: touches against every parent (D 4.4). The counting views follow
   M1's term as written: an event is a commit that is not a merge (at most one parent). PD P2 says nothing about merges;
   M1 says it for the columns. Confirm that the pipeline's change-facts channel (C14) counts the same way.
2. **Renames over time.** Rename detection is mb-REPLAY's parameter, passed through. A rename is one touch (path = new
   path, old path kept) and counts once in n (M1). Not stated: whether the history of the old path joins the new path.
   Here it does not: an event under the old name is a joint event of the old name only.
3. **No moment for E4.** The views need `asked_at` and raise without it; mb-REPLAY says it is None only for E4. What
   moment the counts of an E4 question use is not stated.
4. **Identifier splitting** (PD 174-175 says only "identifiers split"): rule in `text.py`'s docstring. Open points: letters
   and digits are never cut apart (`utf8`, `md5` whole); the unsplit identifier is not also indexed; everything is
   lower-cased; non-ASCII letters count as letters (Python `isalnum`) and the index uses `unicode61` with diacritic
   folding off. A query is the OR of its distinct words.
5. **BM25 settings.** FTS5's own bm25 (k1 = 1.2, b = 0.75; not settable); every column weight 1 unless `weights` is
   passed. PD 188's trigger for Tantivy (a 400-word question over 50 ms on the largest repository) is not measured here.
6. **What each link kind is** (M1 names five kinds and gives no resolution rule; PD 58 says "resolved by name"). Built as
   the plain reading, in `links.py`'s and `imports.py`'s docstrings: (a) a Python module resolves to `a/b/c.py` or
   `a/b/c/__init__.py` as the whole or the tail of a path (a source root is not known); relative imports from the
   importing file's folder; JS/TS relative specifiers only, probing the extensions `.ts .tsx .js .jsx .mjs .cjs .mts .cts`
   and `index.*`; no `tsconfig` aliases, no packages. (b) "Name matched but unresolved" is read as: two or more files
   match, for an import and for a call name; one edge to each. (c) `use`: a call name defined (function, method, class;
   last part of a qualified name) in exactly one other file; no scoping by the file's imports; a name the file defines
   itself makes no edge; a common name defined in many files makes an edge to each, uncapped. (d) `test_import` is an
   edge in addition to the `import` edge of the same pair, not instead of it. (e) `test_name`: every non-test file in any
   folder or language with the same `core` name. (f) Folder sibling: the same folder string (root files are siblings).
   (g) Joint change: events of M1, the canonical kernel, partners are any path the event touched (also a file no longer
   in the tree; `neighbors` keeps only files of the tree).
7. **Imports of languages without a rule** are kept as `import_units` rows with status `unsupported`, no edge. Spans of
   a file in a language with no offline grammar raise (`GrammarUnavailable`, mb-PARSE point 1); mb-GRAM landed later and
   was not exercised here.
8. **Vectors.** Dimension is the matrix's own (768 for CodeRankEmbed is not enforced); no normalisation (stored as
   given: whether the encoder's output is unit length is the encoder unit's); a value outside float16 or not finite
   raises; rows sorted by id; ties by id. The text handed to the encoder is mb-REPLAY's (`encoder_text`), unchanged.
9. **One store per question view, not per repository.** PD 172 says one file per repository with views at the moment;
   mb-REPLAY gives one tree and one history per question. The store here is built from one replay, so a repository's
   questions each build one (re-parsing the whole tree). Not measured; the refresh at use (C09) is not in this build.
10. **Lines outside any definition span** (mb-PARSE point 3) have no span here either; nothing in the stores maps label
    lines to spans.
11. **Parser settings.** Window size, overlap and token counter are `ParseConfig`'s required arguments; the tests use
    fixtures (20, 5, whitespace words) as the other units do.
12. **Not compared across clones:** vectors (M15 point 4: they follow from the text) and the row of exact columns (mb-GCOL).

No gate refused a call. A heredoc of about 9 KB in one shell call was cut by the shell (the known limit); the file was
written with the file tool instead.

DONE
