# Piece 3a.2: upkeep off the path, set points, promotion, the freeze

Brief `~/ctree-build/briefs/3a.2-upkeep-setpoints.md`. Units on `build`: ct-upkeep (2d30b9e5, landed 31970ece),
ct-setpoints (a5bd5632, landed 4e71bb93), ct-promote (38bcf0b7, landed a9d7ee7a), ct-upkeep-wire (91bb88c6, landed
38d98239), ct-upkeep-notes (this file). Tests in `ctree-counts:1`, network off; 419 ctree tests pass at 38d98239. Work
and the end-to-end run: `~/ctree-build/scratch-3a.2/`. Line references: **D** = `03-architecture/window-part/
CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`, **A** = `03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md`.
The catalog per kind (T0) is cut (VERDICT-0.6 line 167) and not built.

## On one page

```
hook event (any)        resident server, main loop        background line (2.8: one thread, in order)
----------------        --------------------------        ------------------------------------------
                        reply as before; no upkeep  ───▶  landing, keyed filings ... when the queue is empty:
                                                          IDLE = store.upkeep.idle(cfg): views + cold marks
between jobs (the runner):  python -m store.upkeep --config <hook config> --between [--apply]
                            = upkeep, one set-point step, one promotion step; each honours "freeze"
```

**Upkeep (D9; `store/upkeep.py`).** Programs only. A *key* is a place an entry is filed at. Its *demand* is the
lookups at a place under it (outcome.jsonl `places`) plus the deliveries of its entries (the per-session logs). Its
*change* is the journal records since its last view that touched one of its entries or pointed at one. Worth = change
× demand (D 751-756); keys are viewed in that order, at most `view_budget` (16) a run; the rest wait for the next idle.
A view that changed queues the keys its entries point at (supersedes, differs) if their own change is at least 1, with
the need of the view that queued them. A key with no demand is never rewritten (D 757). A *view*
(`<home>/upkeep/views.json`) is a key's live entries (not superseded, not cold), binding first, their states, the due
ones and, when a map is given, the trace items that differ from it (stale by hash, D 766). Nothing reads views yet: the
lookup reads the journal's fold, which is always current; views are what T1's loader would take. **Cold** (D 762-765):
an unconfirmed entry with no mark of worth (filed, witnessed, repeated, a later entry differing from it) in the last
`cold_after` (6) places of places.jsonl gets one `cold` record in the journal: the only record upkeep writes, a mark,
never a claim. A cold entry leaves `at_place`, `with_handle` and `by_words`, stays reachable by `get(id)` (so the
hand-over still finds it), is counted in `count()`, and the next witness, repeat or differing entry warms it.

**Set points (D10, S9; `store/setpoints.py`).** Each has a start value, a bound per step, limits and a pair of errors
counted by programs from the journal and the outcome log, in one unit per pair. A step moves it by its bound toward the
side whose errors are larger, not inside a dead band (the two within 25 % of the larger, or both 0), clamped. The file
is `<home>/upkeep/setpoints.json`; the journal's fold reads `witnesses` and `contest_at` from it at open; `--apply`
writes `budget_chars` and `handover_chars` into the hook config. Frozen, a step reads nothing and writes nothing.

| set point | start | bound, limits | too low costs (counted) | too high costs (counted) |
|---|---|---|---|---|
| budget_chars (D5) | 9,000 | 900, 2,000-9,000 | items left out or overflowed by the budget | items packed in the last 900 characters |
| witnesses (D7) | 1 (ruling: owner only) | 1, 1-3 | deliveries whole of entries later marked against by a check or correction | deliveries as hint of entries a check or use witnessed and nothing marked against |
| contest_at (D7) | 1 | 1, 1-3 | deliveries labelled contested of entries a check or use witnessed | deliveries whole of entries with marks against below the set point |
| rarity (D4) | 0.001 | start only | its pair needs the used rule over transcripts | |
| score_floor (D4) | unset | start only | as above | |
| read cut (D6) | 200 lines, 0.5 share | start only | needs transcripts (tokens never referred to; second reads) | |
| general_budget (D9 4) | 2,000 characters | start only | T1 not built: nothing loads the tier, so neither side is counted | |
| cold_after, view_budget | 6 places, 16 views | start only | not in D10's table | |

**Promotion (D9 point 4; `store/promote.py`).** One entry a step, only a settled one (state settled, not due, no mark
against, not superseded: an owner's ruling that is due or marked against stays out although its state reads settled),
delivered in at least 2 sessions, earning = the sessions it was delivered in, under `general_budget`. When full, the
least earning leaves (back to the store, nothing deleted) only for one that earns more. An entry that differs from a
promoted one stays out; a ruling's clash is listed for the owner's page. A promoted entry no longer settled, due or
contested is demoted at every step. **Where it goes:** `<home>/upkeep/general.json`, the general tier's list for the
site record (T1; A 637 "The store's upkeep promotes settled entries into the site record (T1)"). T1 is kit v2's
loaded prefix, not built here; T0 is cut; T2 (the start packet) is per session and is not the general tier (D 216-218,
D 238), and feeding the list into the packet would give the line arm in 3a.4 a source the stock and compact arms lack.
So no built path loads it; a promoted entry is still delivered at the act (T3) as before.

**The freeze (S9).** One switch: `"freeze": true` in the hook config (`Config.freeze`). With it on: no set point
moves and its file is not written; nothing is promoted; nothing goes cold; views (derived) are still made. Demotion
still runs (see choice 6); it cannot fire unless an entry's state changes during the run.

## Invariants and their tests (every wrong version listed was run and fails)

| invariant | test | wrong versions caught |
|---|---|---|
| no upkeep on a hook event's path | `hook/test_upkeep_wire.py::test_no_upkeep_on_a_hook_events_path` | upkeep called inline after a job when there is no resident server |
| upkeep never beside the background writer; at idle | `::test_upkeep_runs_at_idle_on_the_background_line_never_beside_its_work` | upkeep after every job though others are queued; upkeep on its own thread at submit |
| upkeep writes marks only | `store/test_upkeep.py` (records written are `cold` only; the fold refuses cold on a settled, contested or cold entry) | lists not filtering cold; repeat not warming; cold on settled; freeze ignored |
| views: demand, worth, budget, dependants | `store/test_upkeep.py` | key order not worth; worth = change + 1 (no demand rule); dependants never queued |
| a step by at most its bound; not while frozen | `store/test_setpoints.py` | proportional step; reversed direction; no dead band; no limits; freeze ignored; the fold not reading the home's file; a wrong entry's hints counted as right |
| only settled promoted; demoted when due or contested | `store/test_promote.py` | settled by state alone; several a step; freeze ignored; no demotion; budget eviction for an equal earner; no contradiction check; one session enough; the newest leaving |
| freeze through the one command | `hook/test_upkeep_wire.py::test_between_jobs_one_command_and_the_freeze_moves_nothing` | freeze not passed to upkeep, set points or promotion; budget applied while frozen |
| deterministic | `test_upkeep.py::test_the_same_inputs_give_the_same_views`, `test_setpoints.py::test_the_same_inputs_give_the_same_set_points`; end to end below | |

Cheap path: the hook's code path gains one config field; no upkeep code is imported or run in it. 2.3a's 35-event
bridge replay (`~/ctree-build/hook-2.3a`, own containers `ctree-hook-23a-3a2*`, removed), interleaved today with a
copy of 27ea7ba8 (the line before 3a.2): base median 174 ms, p90 333 ms (175 calls); 3a.2 median 181 ms, p90 362 ms
(175 calls); pass-to-pass spread 154-286 ms median on both. Both are above 2.3a's own figures (93 / 121 ms on 5 Dec)
because the machine is loaded now (other pieces' containers); no difference from 3a.2 shows beyond that noise.

## End to end (copies of trial2-runs/{T1,T2,L1,L2} journals and hook logs; originals' sha256 checked unchanged)

`scratch-3a.2/e2e.py`, results `e2e-T1-T2.json`, `e2e-L1-L2.json`; T1 and T2 with the map of their last place
commit (L1 and L2 have none), run 2026-12-09 about 17:13 UTC.

| run | records | keys / in demand | views made (left) | upkeep time | stale by hash / due in views | cold | promoted (step 1) |
|---|---|---|---|---|---|---|---|
| T1 | 296 | 36 / 36 | 16 (20) | 21.6 s (map read) | 14 / 33 | 0 | ks-private-not-committed-53841e (393 ch) |
| T2 | 275 | 36 / 36 | 16 (20) | 8.8 s (map read) | 11 / 30 | 0 | ks-private-not-committed-53841e |
| L1 | 128 | 39 / 38 | 16 (22) | 0.50 s | 0 / 0 | 0 | ks-verify-gate-8ed1d0 (287 ch) |
| L2 | 128 | 34 / 33 | 16 (17) | 0.18 s | 0 / 0 | 0 | ks-verify-gate-8ed1d0 |

Highest worth in every run: `work/memory-bench/memory/` (2,058 / 3,080 / 750 / 1,320), then `STATE.md`. No entry went
cold because none is unconfirmed at the end: T1 36 settled, 6 stale; T2 34 settled, 4 stale; L1 41 settled, 1
superseded; L2 42 settled (every filed entry got a witness by check, use or the owner).

Set points, step 1 (low side, high side; unit as in the table): budget_chars 0, 0 in all four (no item left or
overflowed; the largest delivery 5,108 characters, so nothing in the last 900): no move. witnesses 0, 6 (T1), 0, 4
(T2), 0, 2 (L1), 0, 0 (L2): the hint side only, already at its floor of 1: no move. contest_at 0, 0 in all (no mark
against in any journal): no move. rarity, score floor, read cut, general budget, cold_after, view budget: start values
only (why in the table). So no set point moved: the pairs counted today either show no error or push witnesses below
its floor, as VERDICT-2.7 section 4 found by hand.

**The freeze.** From the state after step 1, two copies: a second step with `"freeze": true` moved no set point,
promoted nothing, marked nothing cold, and left journal.jsonl, setpoints.json and general.json byte-identical in all
four runs (it made the 16 views left over, which are derived); the same second step without the freeze promoted the
next entry in every run (T1, T2 ks-gitignore-kept-4cee02; L1 ks-entries-from-events-2345d4; L2
ks-suspect-until-rechecked-d3fdd7). Step 1 run again on a fresh copy gave byte-identical views.json, setpoints.json and
general.json in all four.

## The config 3a.4 must set

- In every arm's hook config, every run: `"freeze": true`. Keep `"budget_chars": 9000`, `"handover_chars": 9000`.
- Every arm's store starts from the same copy of the home, with no `upkeep/` folder (start values: witnesses 1,
  contest 1) or the same one; do not run `--between --apply` inside the comparison.
- Between jobs, `python -m store.upkeep --config <cfg> --between` may run with the freeze on: it makes views only.

## Choices (where the design is silent; the line each fills)

1. *Keys are entry places; demand = lookups at the place plus deliveries of its entries* (D 752-753 "how soon and how
   often acts within its reach are expected (the plan's coming places, the rate of deliveries)"). The plan's coming
   places are not read (the job's state file differs per job).
2. *Change = journal records since the key's last view; budget = views per run, not time* (D 751-753): a count keeps
   the run deterministic; the time is reported.
3. *Pointers = supersedes and differs* (D 754 "through the entries' pointers"); a queued dependant inherits the need
   of the view that queued it, else a key with no demand of its own could never be reached that way.
4. *Cold is a journal record* (D 762-765; D3's marks): the fold is the one state the hook reads, its freshness check
   already covers it, and the record is a mark beside the entry, not in it. The clock is places landed, not hours
   (D9 point 6 keeps the wall clock for ordering re-checks only); cold_after 6 = one stage-2 job.
5. *Marks of worth*: filing, witness, repeat, a later entry differing from it (D 761). A delivery alone is not one
   (the design says "a delivery that was used"); use is the witness by use, which the latest arm does not write.
6. *Demotion runs even frozen*: D7 "no block treats an unconfirmed entry as binding" (D 1056) outranks S9, whose
   reason is that no test grades itself, and demotion follows the entry's state, not its use.
7. *Error pairs priced in one unit per pair, equal weights* (D10 point 2 "under the cost law named for it"); a
   wrong binding is likely dearer than a hint (J5's unequal prices); no price for that ratio is measured.
8. *Dead band 25 %, bounds 10 % of the budget and 1 for counts*: D10 point 4 names both, no figure; chosen.
9. *Earning for promotion = sessions delivered in; at least 2* (D2 point 2: carried only what nearly every act needs).
10. *Set points read at the store's open*; a resident server sees a moved value after it restarts (moves are between
    jobs).
11. *Upkeep at idle runs without a map* (the server's idle hook): the 900 MB map's index took 9-22 s to read here.
    Stale by hash in views comes from the between-jobs command when the config names a map.

## Not yet known

- Whether any set point would move on real work: the counted pairs are empty or one-sided on stage 2's 12 sessions.
- Rarity, score floor, read cut and the general budget have no counted pair (they need the used rule over transcripts,
  or T1).
- Whether ordering views by worth saves anything over viewing every key (D9's refutation): here 33-38 of 34-39 keys were
  in demand, so demand was not uneven; nothing reads views yet.
- Promoted entries and later found wrong (D9's count first): none could be, in one step per run.
- Whether cold entries were ever needed afterwards: none went cold (no entry was unconfirmed).
- The cheap path's p90 against 2.3a's own 121 ms on an unloaded machine: not measured today.

DONE 2026-12-09T17:22:47Z
