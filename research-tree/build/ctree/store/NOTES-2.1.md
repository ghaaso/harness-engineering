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
