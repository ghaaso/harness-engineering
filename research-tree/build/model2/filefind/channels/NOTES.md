# mb-CHAN notes (plan rows C11 to C16; spec M1 for H and P)

Kept in this folder (one of the unit's own paths), not at the copy's root. Written as the work went; the last line is
written last.

## Read before code (2026-12-02)

OVERRIDES.md; the three worker skills (reference text only); the common brief; the row `mb-CHAN.json`; LANDING-NOTES;
spec "Names used here", "Shortfalls", M1 in full; INVENTORY rows C11 to C16; PD P2, P3, P4 (lines 100-241);
`count4.mjs` (the fusion: `RRFK`, `channelRanks`, `rrf`); mb-STORES and mb-QUEST notes and code (`changes.py`,
`words.py`, `vectors.py`, `links.py`, `question/record.py`, `names.py`). Copy `C:/model-build/units/mb-CHAN`, branch
`mb/u/mb-CHAN`, cut from `mb/land` at 8563b843.

## What was built (`research-tree/build/model2/filefind/channels/`)

| file | row | what |
|---|---|---|
| `e.py` | C11 | `channel_e(con, record, innermost)`: the record's `named` as `EHit(file, span_id, kind, token, weight, depth)`; `e_file_scores` |
| `l.py` | C12 | `channel_l(con, record, limit=200)`: FTS5 BM25 over the question text, `SpanHit(span_id, file, score)` |
| `s.py` | C13 | `channel_s(con, span_vectors, question_vector, limit=200)`: dot product, top 200 |
| `h.py` | C14 | `channel_h(con, starts, asked_at)`: `{partner: sum over start files of w_s * canonical kernel}` (M1 block A, "canonical") |
| `g.py` | C15 | `channel_g(con, starts)`: `LinkHit(start, neighbor, kind, n)` over the ten directed kinds |
| `p.py` | C16 | `cosine_scores`, `bm25_scores` (the two similarities of M1 block F), `channel_p(con, similarities, asked_at, k=20)`: votes `sim * (1/n) * 0.5**(age/365)` |
| `common.py` | | `TOP = 200`, `RRF_K = 60`, `channel_ranks`, `rrf`, `top_files` (the fusion that picks H's and G's starts), `file_scores` (best span) |

Nothing is chosen where the designs leave a gap: where a value is needed it is an argument (`innermost`, `starts`,
`similarities`, `n` of the fusion), or the text read literally (listed below).

## Tests (21; as printed, each through the lane, network off, `d2-embed-gpu:4`, exit 0)

```
test_channels_hand_worked.py: 15 passed
test_h_bruteforce.py:          6 passed
all of tests/channels:        21 passed in 2.40s
```
- hand-worked (the work is in each test's comment): the rank fusion (ties share ranks; `top_files` on three channels);
  E (path, symbols with m = 2 files at weight 1/2, a Python trace with depths from either end, a module-level frame, a
  name not in the store raises); L (a word in no span, a word in four files, limit, a file scores as its best span); S
  (dot products 1, 0.75, 0.5); H (one start file over a history with a merge, a rename and a file outside the tree; two
  weighted start files; the question's own moment, not the wall clock; refusals); G (nine edges from two start files);
  P (cosine votes, k = 2 and 3; BM25 over messages worked from the formula; the merge is not an event).
- `test_h_bruteforce`: five seeded random histories (merges against both parents, renames, a 51-path event, events after
  `asked_at`, files outside the tree, weighted start files that are partners of each other); `channel_h` equals a recount
  that uses only the Commit/Touch rows, to 1e-12, and the sums are equal. One test pins the 51-path event's 1/51.
- H and P read their columns from M1: H is block A's canonical column (hand case `k1..k3`), P is block F's vote (same).
- Invariants shown failing on a broken copy (one mutation each, same image, then restored; 21 tests run, the count of
  failures): weight w_s dropped from H 6; H with 1/n instead of the kernel 8; H partners outside the tree kept 7; P
  without 1/n 2; P taking the farthest commits 1; P counting merges as events 2; tied ranks not shared 1; RRF constant
  50 instead of 60 1; E depth from the wrong end 1; E weight 1 instead of 1/m 1; G missing two kinds 1; L limit 1 ignored 1.

## Handed back (nothing decided; each is open in the designs and the specification, with its facts)

1. **Weights of the start sets for H** (M1 "start sets": path 1, identifier defined in m files 1/m, trace file 1; the top
   five files of E, L, S fused). H takes `starts` as `{file: weight}` from the caller. Open: a file reached by two
   routes (named and in the top five; named by path and by an identifier); its weight (sum, largest, or one weight per
   start kind as block A's "once per start kind" says). PD 226 says only "starts from the named files and from the top
   five". Also whether the top five carry weight 1.
2. **E's file score for the fusion.** E gives spans and a flag, no score. Built: a file's score is its largest named
   weight (path 1, identifier 1/m, frame 1); a trace file is not ordered by depth in the fusion (depth is kept on the hit).
   Not stated in PD or M1.
3. **Which end of a trace is innermost** is a required argument of `channel_e`: `Frame` has no language and the record
   keeps only in-repository frames, so a depth counts those and not the outside frames between them (M1: "smallest frame
   depth, innermost first"). Python lists the innermost last, V8 first.
4. **A named path in E** gives one file-level hit with no span (which span stands for a file named whole, if any, is not
   given); likewise a frame whose line is in no definition span. Spans of such a file are not all returned.
5. **G's kinds.** PD 114 says "neighbours, kind, direction" from "link edges": built over the ten directed kinds only
   (the stored edges). `folder_sibling` is not in G, `joint_change` is H. Whether G also returns folder siblings is open.
6. **Partners of H and P are files of the tree** (candidates, M1 "a candidate is every file in the tree"): a path touched
   by an event and gone from the tree casts no weight. A start file may itself be a partner of another start file; M1
   does not say whether a start file is a candidate for its own column.
7. **P's pool and similarity.** "Earlier events" = M1's events (not merges; at least one touched path), no time filter
   beyond what the store holds (a later commit would have age 0). The cosine is used as given, a negative one votes
   negatively (the designs say weighted by similarity, not by its positive part). BM25 over messages: documents are the
   events' messages, words as `stores.text.words`, N and the mean length over the events, FTS5's formula (k1 = 1.2,
   b = 0.75, idf floor 1e-6): block F says "once with BM25" and gives none of these; the stores have no FTS table for
   messages. The tie of two equal similarities is broken by sha.
8. **S and P's encoder.** The question vector and the message vectors are arguments; whether the encoder's output is unit
   length (so the dot product is a cosine) is the encoder unit's (mb-STORES point 8).
9. **L's query** is the whole text of the record (mb-STORES point 4: OR of distinct words). For a change question the diff
   in `text` is part of the query; mb-QUEST point 5 leaves open whether the diff is in `text`. No weights over the three
   columns (path, symbol, body): all 1, as `words.search` without `weights`.
10. **The fusion's constant and ranks** are those of `count4.mjs` (60; mean ranks for ties; a score of 0 or less is out),
    as M1 names; the number of files fused for the starts (five) is the caller's.
11. **Merges and renames** are those of mb-STORES points 1 and 2 (merges are no events; a rename is one touch and the old
    name's history does not join the new path). H and P inherit them.
12. **Not built:** the cut of each channel's output into the merge's relative columns (mb-GCOL / the merge unit), the
    "E empty on cleaned issue text" measurement (PD 526), and any measurement of share added (P refuted if under 2 %).

No gate refused a call. Two shell calls with a heredoc over about 8 KB were cut by the shell (the known limit); the files
were written with the file tool instead.

DONE
