# mb-FLOOR notes (plan rows C45, C46; spec block M1, "The floor")

Kept in this folder, not at the copy's root (the root NOTES.md is not this unit's). Last line written last.

## Read before code (2 Dec 2026)
OVERRIDES.md; the three skills (reference text); the common brief; the row `mb-FLOOR.json`; owner's words as the brief
points to them; spec "Names used here", "Shortfalls", M1 in full; INVENTORY C45, C46; LANDING-NOTES;
mb-STORES-NOTES and mb-EVAL-NOTES ("Handed back"); the code of `stores/` (changes, links, words, vectors, text),
`eval/measure.py` (`tie_key`), u4lib `folder_dist_rows`.

## What was built (`research-tree/build/model2/filefind/floor/baselines.py`)
Eight functions, each giving every file of the question's tree (store table `files`) one value, higher better, or None
(no value, never a zero): `counting`, `recently_changed`, `same_folder`, `import_neighbours`, `text_search`,
`named_files`, `trace_files`, `frozen_similarity`. `rank(question_id, values, exclude)` orders them (files with a value
first, then those without; ties by `eval.measure.tie_key`, the shared key); `exclude` is a required argument.
`run_all` gives the eight orders. `Question` carries what the stores do not hold: start files with weights, named files
with weights, trace frames with depth, the question's vector. The forms are those of M1's text, listed in the module's
docstring. Counting uses `changes.joint_pairs` (canonical kernel, half-life 365 d) weighted by the start weight.

## Tests
`tests/floor/test_baselines_hand_ranking.py`, the row's one test, run as the row writes it (lane, network off,
`d2-embed-gpu:4`): `20 passed in 1.60s`. Tree and history by hand in `conftest.py`; each ranking worked in the comment.
Broken copies (one mutation each, same test file, then restored; failures of 20): a never-changed file read as age 0:
2 failed; start weight ignored: 1; an import link counted once per direction: 1; farthest start instead of nearest
folder: 1; dot product instead of cosine: 3. One mutation survived and is an equal program: taking the first matching
span instead of the best for text search (the search returns spans best first, so the first is the best).
The end check (eight scores equal the table's baseline columns on the fixture) is the top session's; mb-GCOL's table
did not exist here.

## Handed back (nothing decided; the designs and the specification leave each open)
1. **Start set when none is given.** INVENTORY C45: "starting files for counting when none named: not defined". Counting,
   same folder and import neighbours raise on an empty start set. What a task-words or error question starts from is
   not stated.
2. **Where start, named and trace files come from.** The floor takes them as inputs (`Question`); resolving paths and
   identifiers in the text, and frames of a trace, is nobody's landed unit that I found. Identifier weight 1/m (M1) is
   the caller's.
3. **Start files in the ranking.** Whether the start files (the patch's files) are candidates is not stated; `exclude`
   is required and the caller says. A start file can score from another start file in counting.
4. **Import neighbours' value.** M1 gives "resolved import links with a start file, either direction": built as the summed
   weight of the start files linked, each once per file whatever the direction. Count of links, indicator or weighted
   sum is not stated. Only `import` edges (not `use`, `test_import`).
5. **Recently changed.** Age from the last event (non-merge, M1) to `asked_at`, clamped at 0; a file never changed has no
   value and ranks after every file with one. A clamped age ties files changed after the question's moment.
6. **Same folder** is the u4lib distance; the weights of start files are not used (nearest start file). A start file not
   in the tree still gives its folder.
7. **Text search** reads M1's "best span BM25" as stores.words.search's score over the question text as given; the
   OR of its distinct words, FTS5 settings (mb-STORES points 4 and 5). Which text (title, body, both) is the caller's.
8. **Frozen similarity** is the true cosine computed here (stores do not normalise, mb-STORES point 8); a zero vector
   raises. A file with no span vector has no value. The encoder and the frozen vectors are not built.
9. **Named files** gives 0 to a file not named (a real zero: the named weight exists for every file).
10. **Tie key** is mb-EVAL's `measure.tie_key` (sha256 of question id and path), imported, so it is the one the models
    use (mb-EVAL point 12 asked for this); mb-GCOL must use the same.
11. **No moment for E4** (mb-STORES point 3): `asked_at` is required here too.
No gate refused a call. Two shell heredocs over about 8 KB were cut; files written with the file tool.

DONE
