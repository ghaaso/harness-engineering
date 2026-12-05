# Piece 1.1a: the lookup, first half (J9 steps 1 to 4)

Code: `lookup/` (`iface.py` the interface, `fake_store.py` the hand-made store; later `scrub.py`, `steps.py`). Tests run
in `ctree-counts:1`, network off, on hand-made fixtures only. Line references: **A** = the architecture
`03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md`, **D** = the second design, **KS** = the knowledge store design,
**V** = `~/ctree-build/VERDICT-0.6.md`.

## The interface (one page: what 1.1b, 1.2 and 1.4 call and get)

Import: `from lookup import ...` (PYTHONPATH holds `research-tree/build/ctree` and `research-tree/build/model2`, as
`in-image.sh` sets). Import `maps` before anything from `filefind.stores` (it makes them load without numpy).

**The call (1.2 calls it; 1.1b reads its result).**
`lookup(act, store, con, *, tree=None, manifest=Manifest(), rarity=RARITY, score_floor=SCORE_FLOOR, scrubber=None) -> Lookup`
- `act: Act(kind, root, time, path=None, range=None, text="", command=None, cwd=None)`: raw, as the hook saw the tool
  call before it ran. `kind` in `place, prompt, edit, error, command`; `root` absolute; `time` UTC; `path` absolute or
  root-relative; `range` (first, last) inclusive.
- `con`: an open mb-STORES map (sqlite3) for reach and the code channels (`maps.map_at`, `refresh_at` or
  `worktree_map`). `tree`: the map of the work tree that the check compares hashes against (default `con`).
- `manifest: Manifest(entries, spans, places)`: what the window holds (1.2 keeps it); nothing in it is offered again.
- `scrubber`: `lookup.scrub.Scrubber`; default made from the process environment and `root`'s `.env` files.

**What it gives: `Lookup(question, binding, others, dropped)`.**
- `question: Question`: J9 step 1's record, every text field scrubbed: `kind, text, time, path, range, places,
  symbols, idents, handles, named, command, manifest`. `named` holds filefind's `Named` items.
- `binding: tuple[Candidate]`: delivered whole and first, in delivery order (rulings first, then the act's own place,
  then neighbours, then id). 1.1b must not score or cut them (J9 step 4: nothing ranks them away).
- `others: tuple[Candidate]`: every other checked candidate, entries and code spans, for 1.1b's score, cut and pack.
- `dropped: tuple[(id, reason)]`: what the check removed (superseded, held by the window, span gone or changed).
- `Candidate(what, id, file, routes, distance, features, labels, entry, hash)`: `what` 'entry' or 'span'; `routes` from
  `ENTRY_ROUTES` (place, area, reach, met_before, ident, tmpl, frames, ctx, doc_ref, action, prose) or `SPAN_ROUTES`
  (E, L, H, G, P: mb-CHAN's channels); `distance` in `place, neighbour, beyond` (D4 point 5); `features` the numbers
  for the score (J11's contract input: `ident_score`, `ident_shared`, `coverage`, and per channel `E, L, H, G, P`);
  `labels` what delivery must show (`hint`, `contested`, `stale:<path>`, `not_when:<text>`, `open`, `cold`); `entry`
  the Entry; `hash` a span's content hash.

**The store's side (1.4 implements `Store`; tests use `FakeStore`).**
- `count() -> int`; `at_place(place) -> frozenset[id]` (exact place key: a file, an area ending in `/`, or `.`);
  `with_handle(kind, value) -> frozenset[id]` (exact; for `ident` its size is the df); `by_words(text, limit) ->
  [(id, coverage)]` (the prose word index, KS 4.1 step 4b's coverage, words the store lacks kept in the denominator at
  the largest IDF; best first, ties by id); `get(id) -> Entry` (KeyError when absent).
- `Entry(id, kind, state, claim, body="", places=(), body_only=False, handles=(), trace=(), not_when=(),
  superseded_by=None)`. `kind` in D3's kinds (decision, finding, dead_end, open_question, convention, fact, ruling);
  `state` in D3's marks (open, unconfirmed, settled, contested, stale, superseded, cold); `places` repository-relative
  (a folder ends in `/`; a ruling's places are what it names); `handles` (kind, value) with kinds `ident, tmpl, frames,
  ctx, doc_ref, action, prose`; `trace` a tuple of `Trace(path, hash, span=None)`: a file by git blob id, or a span by
  its stable id from `maps.span_ids` and its content hash.
- Recipes the write side must share so keys meet: `template(error_text)` (the `tmpl` handle) and
  `command_context(command)` (the `ctx` handle) are stage 0's replayed `error_template` and `command_words`;
  `stem(path)`.

**Settled sizes (V section 3).** `RARITY = 0.001` with the floor of one (rare when df <= max(1, 0.001 * count));
`SCORE_FLOOR = None` (unset set point, D10); `REACH_KINDS` the map's five stored link kinds, one hop; no inner-node
filters; no check of names.

## What was built (unit ct-lookup-a)

- `scrub.py`: `Scrubber(secrets)`, `Scrubber.from_env(environ, root)`; called on every field of the act before anything
  reads it, and on each delivered entry's claim, body and discriminators at return (KS 5.4: write time and return time).
- `steps.py`: `question` (step 1), `entry_candidates` and `span_candidates` (step 2), `check_entry` and the span check
  (step 3), `_binds` (step 4), and `run`, which `iface.lookup` calls. The interface landed in ct-lookup-iface did not
  change.

## Tests (25, in `ctree-counts:1`, network off, hand-made repository and store)

`test_iface.py` 7, `test_scrub.py` 5, `test_steps.py` 13. Each file failed first (collection error with its code moved
out). Plausible wrong versions, one mutation each of `steps.py`, failures of `test_steps.py` out of 13: the act's text
scrubbed after the store saw it 1; no scrub at return 1; reach taken the other way (users of the act's file) 3; rarity
without its floor of one 2; the check made against the map the channels read instead of the work tree 2; code spans
offered without their hash check 1; every settled candidate bound whatever its route 3. In `test_iface.py`: coverage
without the store's missing words in its denominator 1.

## Choices (where the design is silent; each is one constant or one function)

1. *The act's places* (J9 step 1; D4 point 1 speaks of "the path and range"): the act's path when it is a file of the
   map; with no such path (a prompt, an error), the files its text and command name (paths and in-repository frames).
2. *Areas* (D3 point 3 "box, area, place"; D4 point 2 "for a convention, its area"): a place key ending in `/` is an
   area and holds every file under it; `.` is the repository. Found from the act's file's folders; distance `place`.
3. *Reach* (D4 point 2; V section 3): the files that use the entry's file by the five stored kinds, one hop (an entry
   at F reaches an act at P when P has an edge to F). `Entry.body_only` (D4 "a claim that stays inside a body, that
   body") limits reach to the entry's places; it is set by the store's writer (1.4, 1.5), since kit v2's classing of a
   change as escaping its body is not built. A ruling's places are what it names; it reaches their users like any
   other entry unless body_only.
4. *The act's identifiers* (J9 step 1 "the names it holds"): as replayed in stage 0 (names defined in spans that meet
   the range, names referenced in it, the stems of the places, the command's program words, the identifiers of the
   error template), plus the symbol tokens the text names that are in the map.
5. *Rarity and score* (D4 point 2): rare when df <= max(1, 0.001 x entries); score the sum of ln(entries / df), as
   replayed. With the floor unset every rare hit is passed on, even a score of 0 (one entry in the store).
6. *Met before* (D5 point 3; J9 step 2): an exact `tmpl` hit where the template is held by exactly one entry, and that
   entry is settled. Several entries under one template is KS 3.3's ambiguous template, read at lookup time; those go
   on as `tmpl` candidates. A met-before entry is delivered whole (D5 point 3 "gives the entry").
7. *Handles the record makes* (KS 3.3): `tmpl` for error acts, `ctx` for commands, both in stage 0's replayed form
   (`ctx` is the program words without KS's `@ cwd`). `frames`, `doc_ref` and `action` are not made: no recipe is shared
   with a writer yet, and a trace's innermost end depends on the language (mb-CHAN point 3). The store may hold them.
8. *Prose* (KS 4.1 steps 3 and 4): `store.by_words` over the scrubbed text, internal depth 20; every coverage above 0
   goes on with its value as a feature. Abstention thresholds (KS θ, μ) are left to 1.1b's score.
9. *Code channels* (J9 step 2; mb-CHAN): E, L, H, G and P by BM25 over commit messages; S and P by vectors stay off
   (the slot is empty). E's innermost end: `last` when the text says "most recent call last", else `first`. H and G
   start from the act's places (1), named paths and frames (1), named symbols (1/m) and the top five files of E and L
   fused by rank (1); a file reached twice keeps its largest weight (mb-CHAN point 1 left it open). A file-level hit
   (H, G, P, a named path) stands as the file's skeleton span, so every code candidate is a span with a hash. A
   channel's feature is its own value (E weight, L BM25, H weight, G references, P vote), the largest when hit twice.
10. *Distance* (D4 point 5): entries by place or area `place`, by reach `neighbour`, by handles, identifiers or prose
    `beyond`; spans in a place `place`, in a file linked to a place either way `neighbour`, else `beyond`.
11. *The check* (J9 step 3; D4 point 3; KS 5.2): every trace item against the work tree's map (`tree`): a file by blob,
    a span by stable id and hash; a missing one is stale too, named (`stale:<path or span>`). A stored `stale` mark
    without a failed trace shows as `stale:marked`. `unconfirmed` gives `hint`; `contested`, `open` and `cold` are shown.
    A `not_when` discriminator matches when its words, case and spacing ignored, occur in the scrubbed text. A
    superseded entry is dropped with its successor named; the successor is not fetched in its place (it comes by its
    own keys). Code spans: the stable id with the same hash must be in the work tree's map, else dropped.
12. *Binding* (J9 step 4; D5 point 1): settled, brought by place, area, reach or met before, and no label that caps it;
    a ruling whose code changed still binds, labelled stale (KS 1.3, recall first: a missed ruling lets a forbidden act
    through). Order: rulings, then the act's place, then neighbours, then id. Candidates brought by identifiers alone
    carry `hint` (V section 3).
13. *The manifest* (D5 point 6): entries and spans it holds are dropped as `held`. Its places are not used here: whether
    to run the lookup again at a place already read is the hook's (1.2).
14. *The scrubber* (KS 5.4): placeholders are typed and carry no part of the value (a short hash of a phone number could
    be reversed); exact values come from names ending in a secret word (PASSWORD, SECRET, TOKEN, API_KEY, DSN, ...) in
    the environment and the root's `.env*` files, at least 8 characters; a `key=value` value must end at a delimiter so
    code such as `token = get_token()` keeps its identifiers. The root and the path go through the same scrubber, then
    the path is made relative, so a user folder never reaches the record. gitleaks is not used (KS D5, owner's).

## Not yet known

- Time per act on a real repository: the name table is read from the whole map at every call (marked as a shortcut
  in `steps.py`), H walks the history, and a work-tree map costs seconds (NOTES-1.3). 1.7 measures it.
- At the starting rarity the floor of one decides for every store under 2,000 entries: only identifiers held by one
  entry are rare. Whether that is too narrow for 1.5's hand-made store shows only in the trial.
- The ambiguous-template rule sees only the store's entries: a template recorded once but with several real causes
  still counts as met before.
- `body_only` and a ruling's places depend on how 1.5 writes its hand-made store; nothing here checks them.
- The real store's word index (1.4) may rank prose differently from the fake one; only the coverage contract is fixed.
- Nothing was run on real data, a real map or a real store.

DONE 2026-12-05T11:14:07Z
