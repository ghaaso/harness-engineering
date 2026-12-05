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
