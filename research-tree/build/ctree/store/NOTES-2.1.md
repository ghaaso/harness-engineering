# Piece 2.1: the store's journal and index core

Code: `store/` (`journal_iface.py` the interface, the fold and the fake; `home.py` the home rule; `journal.py` the
journal over the home's file, unit ct-journal), plus one added line in `lookup/iface.py` (the widened kinds). Tests run
in `ctree-counts:1`, network off, on hand-made records and temporary folders only. Line references: **A** =
`03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md`, **D** = `03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`,
**KS** = `04-knowledge-store/KNOWLEDGE-STORE-DESIGN-2026-11.md`, **P** = `01-plan/CONTEXT-TREE-BUILD-PLAN.md`.

## The interface (one page: what 2.2a, 2.2b and 2.3 call and get)

Import: `from store.journal_iface import FakeJournal, Repeat, Marks, CHECK_TESTS, ...`; `from store.home import
home_for, check_home, HomeError`; the real store (unit ct-journal): `from store.journal import JournalStore`.

**One object, two sides.** A journal (`FakeJournal()` in memory for tests; `JournalStore(home)` over the home's file)
is the write side below and also a `lookup.Store` (`count, at_place, with_handle, by_words, get`, 1.4's answers: the
read side is 1.4's `JsonlStore` built over the fold's entries), so the lookup and the hook run on it unchanged.

**Write (each call appends one record or raises having appended nothing; `t` defaults to now, UTC).**
- `file(*, kind, claim, job, session, body="", places=(), body_only=False, handles=(), trace=(), not_when=(),
  place=None, supersedes=(), differs=(), because="", slug=None, t=None) -> entry id`. One claim (one line; the body
  holds the rest). `trace`: `lookup.Trace` items; `handles`: (kind, value). Filed unconfirmed (an open question: open).
  Id `ks-<slug>-<6 hex>`, the hex from sha256 of (kind, claim, body, places, trace) as trial/FORMAT.md. Raises
  `Repeat(entry)` when the same content is held (2.2a then records `repeated`), `StoreError` for a bad form, an
  unknown or already superseded id in `supersedes`, an unknown id in `differs`, or `supersedes` without `because`.
- `record(rec, entry, *, t=None, **fields)`, the state records (`RECORDS`):

| record | fields | mark it sets | who writes it |
|---|---|---|---|
| `witnessed` | `by` in check, use, owner; `ref` | a witness (distinct by (by, ref)); clears due | 2.3's witness feed (a passing check citing the entry; an act in its reach that used it, then its check passed); the owner's word |
| `repeated` | `job, session` | one more repeat (never a witness) | 2.2a's test at entry (D7 2 iii) |
| `against` | `by` in lens, check, correction; `ref, because` | a mark against | a lens (J5 d); 2.3 when a delivered, used entry is followed by a failed check or a correction (D7 4) |
| `invalidated` | `cause` in trace, escape; `ref` | due | 2.2b (J7: a footprint item differs; a change escaping its body) |
| `check_proposed` | `check` (an act check, hook/refuse.py's form) | refusal: proposed | 2.2a or 2.2b, from the writer's check |
| `check_passed` | `check` (the same as proposed), `tests` = all four of `CHECK_TESTS` true | refusal: armed | 2.2b's runner (J4: control pair, mutants, self-match, selectivity) |
| `check_failed` | `because` | refusal: disarmed | 2.2b's runner; 2.3 when an armed check refused correct work |

**Read beside the Store.** `marks(id) -> Marks(state, witnesses, repeats, against, due, superseded_by, supersedes,
differs, check, act_check, job, session, place, seq)` (KeyError when absent). `filed_by(job) -> (ids in filing order)`:
what 2.3 lists for a job (the ledger, J3, is not built; the job's state file keeps these ids). `checks() -> {id:
act_check}`, armed only: what may refuse. The hook reads checks from a checks file (`Config.checks`), so 2.3 writes
`checks()` there; the journal's own lines carry no `act_check` key, so the hook's `storefile.checks` finds none in them.

**The state the Store gives** (`Entry.state`, one of D3's marks), first rule that holds: superseded (a later entry
superseded it) > open (an open question) > settled (the owner's word) > contested (marks against >= `CONTEST_AT`) >
stale (due) > settled (distinct check/use witnesses >= `WITNESSES[kind]`) > unconfirmed. Set points (D10, frozen by a
test for its own duration, S9): `WITNESSES` 1 for every kind, `None` for a ruling (owner only); `CONTEST_AT` 1.

**The home.** `home_for(root, base=None) -> Path`: `<base>/<repository name>-<12 hex>`, the hex from sha256 of the real
path of the repository's common git directory (`maps.core.repo_id`), so every worktree of a repository gets the same
home; `base` = argument, else `$CTREE_STORE_HOME`, else `~/.ctree/stores`. `check_home(path)` resolves symlinks and
raises `HomeError` when the path or a folder above it holds a `.git`. Both name the folder; neither creates it.

**The real store (unit ct-journal).** `JournalStore(home, create=False)`: the journal is `<home>/journal.jsonl`; a
missing journal raises unless `create`. `JournalStore.load(path)` opens the journal file at `path`: the hook's config
takes `"store": "<home>/journal.jsonl", "store_loader": "store.journal:JournalStore.load"`.

## The marks: meaning and who sets them

- **unconfirmed** (D7 point 3): filed, no witness yet. Set by filing (2.2a, 2.3). Delivered as a hint.
- **witnessed / settled** (D7 point 3): enough distinct witnesses by `check` or `use` for its kind, or the owner's word.
  Witnesses come from 2.3's feed (landings and tests) and the owner. A lens is never a witness (J5 d); a repeat is not.
- **contested** (D7 point 4; J5 d): marks against at or above `CONTEST_AT`, from a lens or from a delivered entry
  followed by a failed check or a correction. Stays until a superseding entry. Never delivered as binding.
- **due**, read as **stale** (J7): an invalidation by an event (trace or escape) not yet followed by a witness. Set by
  2.2b; cleared by the next witness. A clock never sets it (no `cause` for it).
- **superseded** (D3 point 6; D7 points 2 iv and 6): a later entry filed with `supersedes` and `because`. The old entry
  stays, unchanged, with `superseded_by`. `differs` records "differs, both stand" both ways and changes no state.
- **open** (D3 point 4): an open question until a superseding entry answers it. "Open while work is in flight" needs
  the ledger (J3), not built: not set here.
- **cold** (D3 point 4; D9): not set here (D9's worth is not built).
- **refusal class** (J4): `proposed` -> `armed` (all four tests passed on that same check) -> `disarmed` (a failed
  test or a wrong refusal). A new proposal starts again at proposed. Only an armed check is in `checks()`.
- **the owner's word** outranks programs and lenses: an owner-settled entry stays settled whatever marks against or
  invalidations arrive (they are kept in its marks); only a superseding entry changes it.

## What was built

- Unit ct-journal-iface (`journal_iface.py`, `home.py`, the kinds line in `lookup/iface.py`): the records and their
  fields (`RECORDS`), the marks (`Marks`), the fold (`Fold.apply`: a record is checked whole against the fold, then
  applied; `Fold.entry`, `Fold.marks`), the write and read calls (`Journal`), the fake (`FakeJournal`, the journal as a
  list of records in memory), the home rule.
- Unit ct-journal (`journal.py`): `JournalStore`, the same `Journal` over `<home>/journal.jsonl`. One line per record:
  canonical JSON (keys sorted, no spaces, UTF-8) with `prev` (the rid of the line before, `""` for the first) and `rid`
  (sha256 of the line without `rid`). Append: open with O_APPEND, `flock` exclusive, bring the fold up to date under the
  lock, cut a torn tail, check the record against the fold, one `write`, `fsync`; a failed write is cut back and the
  fold read again. Read: every read call stats the file and folds only the bytes appended since (the freshness check);
  each line's rid and its link to the line before are checked; a bad line refuses the journal with its line number; a
  file shorter than what was read refuses it ("shrank"); a last line without its newline is not read. The home holds
  nothing but the journal.

## Tests (32 in `store/`, in `ctree-counts:1`, network off; all 205 ctree tests pass)

`test_journal_iface.py` 17, `test_home.py` 3, `test_journal.py` 12. Every file failed first (collection error, its
module not written). 1.4's tests use fixed ids that are not content hashes, so they run as one comparison
(`test_the_journal_answers_as_1_4s_store_on_its_fixture`): the journal built from 1.4's fixture by filings and
witnesses gives `JsonlStore`'s answers on every place and handle key, every query of 1.4's tests at limits 1 and 10,
and every entry. 1.4's lookup test runs on the journal; the hook (1.2) runs on it with only its config changed
(delivery at a place, no refusal by a proposed check, refusal by an armed one, no hook error logged).

Wrong versions, one mutation each, run against these tests: 27 of 27 caught. Journal: no lock; the fold not brought up
to date under the lock; no rid or chain check; a torn tail not cut; a shrunk file not seen; the index read once. Fold:
a lens as witness; a check settling a ruling; the owner's word undone; due kept after a witness; witness records
counted, not distinct; arming a check other than the one tested; arming on a failed test; a failed check still
refusing; several claims in one entry; a supersession without its reason; the old entry not marked; content fields
taken on a state record; the same content filed twice; an id not checked against its content; invalidation ignored;
marks against ignored; nothing applied. Home: only the home itself checked; a home by name only; no realpath; symlinks
not followed (this one first passed: the test's link pointed at the worktree root, whose `.git` shows through a link;
the test now links into a subfolder).

## Measured (once, in the image, on the container's own disk, 1,000 entries and 4,000 witness records, 1.6 MB)

Filing: median 1.0 ms, p90 1.4 ms, max 9.5 ms. A state record: median 0.6 ms, p90 1.2 ms, max 16.6 ms. Opening the
store and building the index (what the hook pays per event when it loads the store anew): 122 ms. A read right after a
write (the read side rebuilt): 14 ms. `by_words` on a built index: 2 ms.

## Choices (where the design is silent; the design line each fills)

1. *One JSON-lines file per home, records chained* (KS 3.1's journal "append-only, immutable event records ... named by
   the sha256 of its bytes"): KS's file per event serves git replication and NTFS renames (KS-F3, KS-8), neither taken
   (P stage 2: "KS-8 (a second host)" not taken). One file lets the hook's config name it (`Config.store` is read as a
   file by `hook/storefile.py`). The rid is KS's "hash equals name"; the chain adds what a set of named files cannot
   show: a removed or moved record.
2. *The index in memory, rebuilt at every open, kept fresh by reading appended bytes* (KS 3.1's index "rebuilt from the
   journal", its freshness check). KS's SQLite file keyed by tool versions is not built: a projection never written
   cannot be stale or of another version. The read side is 1.4's `JsonlStore` over the fold's entries, so its answers
   are 1.4's by construction.
3. *Several writers: `flock` on the journal, the fold read again under it, one write and fsync; readers take no lock*
   (KS-1's concurrency, KS-F2: Lamport counter and `BEGIN IMMEDIATE`). The line order is the total order; nothing is
   renamed, so KS's no-replace publish has nothing to guard.
4. *A torn last line is not read and is cut at the next append* (KS 3.1 "nothing is ever lost"; a half record was
   never acknowledged to its writer, and a record glued onto it would refuse the journal for good).
5. *Entry id `ks-<slug>-<6 hex>`*, the hex from the content (KS 3.2; trial/FORMAT.md's fields). The same content filed
   again raises `Repeat`; what counts as a repeat "on the same keys" (D7 2 iii) is 2.2a's.
6. *One claim = a one-line claim, the rest in the body* (D3 point 2 "the claim in a line or a few"; 1.1a's
   `Entry.claim` is "the headline: the writer's own line"). A state record cannot carry content fields.
7. *Witnesses counted distinct by (by, ref); one settles any kind but a ruling; a ruling only by the owner* (D7 point 3
   "How many witnesses a kind of entry needs is a set point (D10)": starting value chosen here; J4 "A ruling is settled
   by the owner's word"). A repeat is never a witness (D7 point 3: "not the same model reading again").
8. *One mark against makes contested* (D7 point 4 "after enough marks"; J5's unequal prices: a wrong mark costs a label,
   a wrong settling costs every act it binds). Contested stays until a superseding entry.
9. *The owner's word outranks programs and lenses* (D7 point 3, J4; what a lens or an invalidation does to an
   owner-settled entry is not said): its state stays settled, the marks are kept. Same reason as 1.1a's choice 12: a
   missed ruling lets a forbidden act through.
10. *Due is cleared by the next witness of any kind; earlier witnesses still count* (J7; KS 5.2's early cutoff: a
    passing check re-stamps). A clock has no cause in `CAUSES` (J7: "the clock never changes a mark").
11. *Open* is an open question's state until a superseding entry answers it. D3's "open while work is in flight" needs
    the ledger (J3, not built); cold needs D9: neither is set.
12. *The refusal class*: `check_passed` must carry the very check proposed and all four of J4's tests true; a failed
    test or a wrong refusal disarms; testing again takes a new proposal (KS 3.4's control pair re-demonstrated).
13. *Act checks are stored under `check`, never `act_check`*: `hook/storefile.py` takes any line's `act_check` without
    marks, so an unarmed check would refuse. 2.3 writes `checks()` (armed only) to the hook's checks file.
14. *The home*: `<base>/<name>-<12 hex>` over the real path of the common git directory (`maps.core.repo_id`, 1.3's
    "one name for a repository's store"); base `$CTREE_STORE_HOME`, else `~/.ctree/stores`; refused when a `.git`
    lies at or above the resolved path (KS 3.1 "never ... inside any work tree"; S11 "per repository and per machine,
    outside every worktree"). KS's OneDrive and AppData guards are Windows paths and are not ported.
15. *The widened kinds* are one added line in `lookup/iface.py` (1.1a's file changes only by adding); FakeStore and
    JsonlStore take them too. `store/BINDING_KINDS` already held `do_not_apply` and `trap`.
16. *Records are strict*: a kind or a field the journal does not take is refused (KS-1: an older reader refuses newer
    events rather than misread them). `t` is provenance only; order is the journal's.
17. *`differs`* ("differs, both stand", D7 2 iv) is kept on both entries and changes no state.

## Not yet known

- J2's refutation (the write path keeping up at an entry per place boundary): the numbers above are from the
  container's own disk; the home on Colima's bind mount (where a session's hook reads it) was not timed, nor fsync
  there. The hook loads the store anew at every event (1.2's `core._handle`), about 122 ms at 1,000 entries; a resident
  `JournalStore` kept by the daemon pays only the appended bytes. That is 2.3's choice; the hook is unchanged here.
- `flock` between the macOS host and the Colima VM over the bind mount: not tested. All writers should run in the image
  (one VM kernel).
- The journal is never compacted (KS-F6's rollup was for lookups, which are not journaled here: the hook's own log
  keeps them, S10). Growth is per entry and per mark; the open cost grows with it.
- 1.5's hand-made store is not imported: 26 of its 33 ids no longer match their content (edited after the ids were
  made), so filings would give new ids, and its witnesses are prose in each body. An import is not built.
- Whether one witness and one mark against are good starting set points: only 2.5 and 2.6 show it.
- A deleted home loses the store (KS's backup, restore and second host are not taken).

DONE 2026-12-05T15:02:03Z
