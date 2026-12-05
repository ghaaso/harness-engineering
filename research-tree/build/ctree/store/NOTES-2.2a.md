# Piece 2.2a: filing by a program, the test at entry, the witness states

Code: `store/gate_iface.py` (the call, the result, the shared scrub step, the witness calls, the fake; unit
ct-gate-iface) and `store/gate.py` (the test at entry; unit ct-gate). Tests run in `ctree-counts:1`, network off, on
hand-made claims, hand-made repositories and their maps. Line references: **A** =
`03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md`, **D** =
`03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`, **KS** =
`04-knowledge-store/KNOWLEDGE-STORE-DESIGN-2026-11.md`, **N2.1** = `store/NOTES-2.1.md`.

## The gate's call (one page: what 2.3b, the witness feed and a lens call and get)

Import: `from store.gate_iface import Claim, Verdict, FakeGate, scrub_claim`; the real gate (unit ct-gate):
`from store.gate import EntryGate`.

**Make it once per store:** `gate = EntryGate(journal, scrubber)`. `journal`: a 2.1 journal (`JournalStore` or
`FakeJournal`). `scrubber`: the lookup's `lookup.scrub.Scrubber`, the very one the hook builds
(`Scrubber.from_env(root=...)`), so a text is scrubbed the same way on the write path and the read path.

**File an entry:** `gate.file(claim, maps=(commit_map, worktree_map)) -> Verdict`.
- `claim`: a `Claim`, the session's entry as written, with Journal.file's fields (`kind, claim, job, session, body,
  places, body_only, handles, trace, not_when, place, supersedes, differs, because, slug, t`). Raw: the gate scrubs it.
  `place` is the place boundary it is filed at; with no `places`, the gate files it at `place`.
- `maps`: open mb-STORES maps (`sqlite3` connections): the map of the commit the entry is filed at and the work tree's
  map. A name resolves when either holds it. No map: refused (the names cannot be tested).
- One call appends at most one record. Nothing is ever written on a refusal or a contradiction.

| `v.outcome` | what happened | what the caller does |
|---|---|---|
| `filed` | `v.entry` is the new id, `v.state` unconfirmed (open for an open question) | keep the id (the job's state file) |
| `repeat` | the same claim is held as `v.entry`; one `repeated` record was put on it (never a witness) | nothing more |
| `contradicts` | `v.conflicts`: held entries on the same keys whose claim is opposed; nothing written | put them in front of the writer; file again with each conflict's id in `supersedes` (with `because`) or in `differs` |
| `refused` | `v.reasons`: `(test, text)`, test in `scrub, form, names`; `v.nearest`: `(name, (nearest valid names))`; nothing written | show both to the writer; file again |

`v.scrubbed`: the placeholder kinds the scrubber put into the claim (`<secret>`, `<jwt>`, ...), never a value.

**The witness calls** (same object; each scrubs its text, appends one record or refuses having appended nothing):
- `gate.witness(eid, by, ref)`: `by` in `check` (a check that passed and cites it), `use` (an act in its reach used it
  and its check then passed), `owner` (the owner's word). A lens is refused (the journal's `WITNESS_BY`).
- `gate.lens(eid, agrees, ref, because)`: agreement adds nothing (outcome `ignored`); disagreement is a mark against
  by `lens`. A lens can make an entry contested, never settled.
- `gate.against(eid, by, ref, because)`: `by` in `check`, `correction` (a delivered, used entry followed by a failed
  check or a correction), or `lens`.
- Outcome `recorded` with `v.state` after it, or `refused`.

**The fake (for 2.3b's tests):** `FakeGate(journal, verdicts=(), scrubber=None)`: no map and no test at entry. Each
`file()` call is kept in `.calls` as `(claim, maps)`; scripted verdicts come back in order; with none left the claim is
scrubbed and filed as given (or is a repeat of the same content, or refused for its form by the journal). The witness
calls are the real ones.
