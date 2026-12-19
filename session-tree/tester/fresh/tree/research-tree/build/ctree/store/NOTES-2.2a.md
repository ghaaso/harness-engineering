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

## The test at entry, as built (`store/gate.py`)

In this order; each test sees only what the one before let through; the first that refuses ends the call, having
written nothing (A S2 as tuned: a program run per entry, no model on the path).

1. **Scrub** (KS 5.4; the brief's "one scrubber"). Every text of the claim (claim, body, places, place, handles,
   not_when, trace paths and spans, supersedes, differs, because, job, session, slug) goes through the lookup's
   `Scrubber` in one walk (`gate_iface.scrub_claim`), so no field can be missed. The journal only ever sees the
   scrubbed claim; the verdict names the placeholder kinds put in, never a value. An error in the scrubber refuses
   (`("scrub", <error type>)`; the message is not shown, it may hold the value). Because the stored text is the
   scrubbed text, the lookup (which scrubs the act first) now matches a `not_when` that holds a live secret: 1.1b's
   open point is closed for every entry filed through the gate.
2. **Form** (D7 2 i: one claim, a kind, what it rests on). A kind of `ENTRY_KINDS`; the claim one non-empty line;
   a job and a session; lists as lists of texts; handles of `HANDLE_KINDS`; trace items as `lookup.Trace`; at least one
   place or trace item; a supersession with its reason. With no `places`, the entry is filed at its `place`.
3. **Names resolve on the map** (D7 2 ii; D5 point 4). Every place and the filing place (a file of the map's tree,
   parsed or listed unparsed; an area holding one; `.`), every trace path, every trace span's stable id
   (`maps.span_ids`), in the map of the commit it is filed at or the work tree's; every entry id in `supersedes` and
   `differs` is held. **An entry that fails it is refused at entry**, with each unresolved name and its nearest valid
   names (`difflib`, 3 at most; spans from the same file only). Why refused, not filed with a mark: the lookup reaches
   an entry by place only when the place is a file of the map (`lookup.steps._rel`) or an area above it, so an entry at
   a name in neither map is never delivered by place, and a trace that resolves to nothing is labelled stale at every
   delivery and never binds; filed with a mark it would read as stored knowledge that cannot be found. The only mark
   the journal has for it is a mark against (contested for good, N2.1 choice 8). And the writer is there at that
   moment (D7 2: "at that moment") with the nearest names in hand: the price is one more program run.
4. **Repeat** (D7 2 iii). A held entry of the same kind on a common key whose claim is the same as words (`words`:
   case, punctuation, spacing, a plural or verb `-s`, the auxiliary *do* ignored): nothing filed, one `repeated`
   record on the held entry (job and session of the writer). Never a witness: a repeat changes no state (N2.1 choice
   7). The exact same content is also caught by the journal's own `Repeat` and handled the same.
5. **Contradiction** (D7 2 iv). The program rule: a held entry, not superseded, on a common key, whose claim is
   `opposed`: the same words with the polarity turned (*beta returns one* / *beta does not return one*) or with one word
   changed (*beta returns two*; *docker has 4 cpus*), of any kind. Nothing is filed: the verdict puts every such entry
   in front of the writer (`v.conflicts`, scrubbed on return), who files again naming each one in `supersedes` (with
   `because`) or in `differs`. **What it does to both entries:** supersedes: the held entry is marked superseded
   (kept, with `superseded_by`), the new one is filed with `supersedes`; differs: the new one is filed and both carry
   each other in `differs` ("differs, both stand", no change of state, N2.1 choice 17). A claim that leaves a conflict
   unanswered is not filed, so a contradiction the rule finds never leaves both entries unmarked. The program does not
   choose the answer (D7 2 iv: "the program does not judge who is right").
6. **Filed**: unconfirmed (open for an open question) until a witness; `v.entry`.

The keys a repeat or a contradiction must share ("on the same keys"): the entry's places and its handles except prose,
each matched exactly (`Store.at_place`, `Store.with_handle`).

## The witness states (J5: a lens only against; S7 as tuned)

| call | record | effect on the state (2.1's fold) |
|---|---|---|
| `witness(e, "check", ref)` | witnessed by check | a check that passed citing it: settles any kind but a ruling (`WITNESSES` 1) |
| `witness(e, "use", ref)` | witnessed by use | an act in its reach used it and its check then passed (2.3's feed): as a check |
| `witness(e, "owner", ref)` | witnessed by owner | settles any kind, a ruling only this way; outranks marks against |
| `witness(e, "lens", ref)` | none: refused | a lens is never a witness |
| `lens(e, agrees=True, ...)` | none (`ignored`) | agreement adds nothing |
| `lens(e, agrees=False, ...)` | against by lens | contested (`CONTEST_AT` 1) until a superseding entry |
| `against(e, "check" or "correction", ...)` | against | contested, as above |
| a repeat (file) | repeated | none: never a witness |

So the only ways to settled are a program check, a use followed by a pass, and the owner's word; a lens can only move
an entry towards contested.

## Tests (42 in `store/`: `test_gate_iface.py` 12, `test_gate.py` 30), in `ctree-counts:1`, network off

Each file failed first (collection error, its module not written). The invariants of the brief, each with a test a
plausible wrong version fails:
- nothing unscrubbed reaches the journal: a live secret, a JWT and a mail address in every field, the journal file's
  bytes read back; a scrubber that errs files nothing; a not_when with a live secret matches at the act through the
  real lookup on the journal (one scrubber);
- a lens never settles: three agreeing lenses leave the entry unconfirmed and the journal unchanged; a lens as witness
  refused; a disagreeing lens makes it contested; a check does not settle a ruling, the owner does;
- an unresolved name never files: a wrong place, filing place, area, trace path or span (each with its nearest name),
  an unknown superseded or differing id, no map; a name only in the work tree's map or only in the commit's resolves,
  as does a file the map lists unparsed;
- a contradiction never leaves both entries unmarked: the rule on its own (opposed pairs and non-pairs), the conflicts
  put in front with nothing filed, a partial answer refused, supersedes and differs marking both, a superseded entry
  no conflict, prose not a key, and a run of 16 filings after which every opposed pair on a common key is marked.

Wrong versions run against the tests, one mutation each: 27 of 27 caught in `gate.py` (the raw claim filed; only claim
and body scrubbed; a scrubber error swallowed; no rests-on test; the trace's paths or spans not checked; the filing
place not checked; only the first or only the last map read; unparsed files missed; areas taken unchecked; entry ids
left to the journal; no nearest names; a near repeat filed as new; a repeat written as a witness; a repeat across
kinds; a repeat by exact text only; a contradiction filed at once; a changed word not seen; superseded entries as
conflicts; answers ignored; prose as a key; held entries compared unscrubbed; `do` kept; no stem; `not` or `n't` not
seen) and 6 of 7 in `gate_iface.py` (the seventh, a lens accepted by `witness()`, is refused by the journal anyway,
so the gate's own check was removed).

## Time per entry (`store/bench_gate.py`; synthetic repository and store; image on the Mac; one run each)

| files, entries held | filed | repeat | contradicts | answered (filed) | refused (names) | first call |
|---|---|---|---|---|---|---|
| 300, 0 | 1.9 / 2.7 / 8.0 ms | | | | | 14 ms |
| 300, 1,000 | 12.3 / 15.0 / 23.0 | 10.9 / 13.3 / 21.3 | 10.1 / 14.8 / 22.5 | 1.0 / 1.1 / 3.6 | 2.3 / 2.7 / 4.5 | 23 ms |
| 1,000, 5,000 | 73 / 185 / 571 | 68 / 127 / 516 | 65 / 119 / 373 | 1.5 / 3.2 / 177 | 7.4 / 12.9 / 30.4 | 217 ms |

Median / p90 / max of `gate.file`, the journal on the container's own disk (fsync included). What the numbers say:
the gate's own tests and the write cost 1 to 2 ms (the *answered* column: a filing whose store view was fresh). The
rest of every other column is one rebuild of 2.1's read side (the `JsonlStore` view over all entries), which happens at
the first read after any write, about 10 ms at 1,000 entries and 65 ms at 5,000, growing with the store. Whoever reads
first after a write pays it (the gate's next filing, or the hook's next lookup), so it is the write path's cost per
entry, not the gate's alone. The first call reads the map's names once per map file (a few ms on a small map, 217 ms
at 1,000 files and 13,000 spans); the resident hook already keeps the span ids warm, so on its server only the areas
are new.

## Choices (where the design is silent; the design line each fills)

1. *An unresolved name is refused at entry, never filed with a mark* (D7 2 ii; D5 point 4 "flagged, with the nearest
   valid names"; the brief's "write what it becomes"). Why: above, test 3.
2. *The names checked are places, the filing place, trace paths and spans, and entry ids; not ident handles, not
   doc_ref* (D7 2 ii "every pointer and name"; the brief's "a path or symbol"). In 1.5's hand-made store the ident
   handles are phrases, numbers, tool and branch names (`arm T`, `1.170`, `uv`, `work/kit-bench`) that no map holds,
   and the lookup's ident route matches them against command words and error identifiers as well (`steps.question`),
   so a map cannot refute one. A symbol is named through a trace span's stable id (`path#kind:symbol`), which is
   checked. A doc_ref has no defined form (a design section, a URL).
3. *A trace's hash is content, not a name: not tested at entry* (J7). Its drift is the lookup's `stale:` label and
   2.2b's `due`; refusing it would make the writer re-attach a hash it did not read.
4. *"On the map"*: a file of the tree, parsed or listed in `ctree_unparsed` (0.3a: "unknown, never no symbols"), an
   area holding one, `.`, a span's stable id; in either map given. *No map: refused* (the names cannot be tested;
   fail closed, as the scrubber).
5. *Filed at its place when it names none; rests on a place or a trace item* (D7 point 1 "filed by a program under
   exact keys computed from its attached part (place, ...)"; D3 point 2 "what it rests on, as pointers").
6. *One claim = one line* (N2.1 choice 6). No test of one sentence: abbreviations (*e.g.*, *i.e.*) would trip it.
7. *The keys are places and handles but prose, exact; one common key is "the same keys"* (D3 point 3: the place path
   and the identifiers are keys; prose is matched by words). Exact keys keep the test an index lookup per key.
8. *A repeat is of any held state, the same kind, the claim compared as words, the body not compared* (D7 2 iii says
   "a settled entry"; a duplicate is useless whatever the state, and a repeat changes no state, so an unconfirmed one
   is not settled by repeats; D3 points 2 and 6: the claim is the entry, more detail is a refinement). A repeat of a
   superseded entry is recorded on it and comes back with state `superseded` (its successor in `marks`): not refiled.
9. *The contradiction rule: polarity turned, or one word changed; any kinds; superseded entries left out* (the brief's
   "same keys, opposed claim"). Broader (every entry on the key) would put every neighbour in front of every writer
   (D7's refutation: the test costs more calls than it saves); narrower (negation only) misses a changed value.
   English negations and a light stem only.
10. *No default answer to a contradiction* (D7 2 iv: the writer says, the program records). Nothing is filed until
    every conflict is answered.
11. *Held entries are scrubbed before they are compared or shown* (KS 5.4 "scrub on return"): an entry filed raw
    before the gate compares as one filed through it.
12. *A lens's agreement writes nothing at all* (J5 d "adds nothing"); its disagreement is one mark against, as any.
13. *The writer's act check is not taken at filing*: `check_proposed` and its four tests are 2.2b's (N2.1 lists the
    record as 2.2a's or 2.2b's).

## Not yet known

- Two writers at once: between the gate's tests and the write, another session can file a near repeat or an opposed
  claim; only exactly the same content is caught under the journal's lock.
- A session can supersede a ruling the owner settled (2.1 lets any superseding entry change it); whether only the
  owner's word may is not decided. A conflict shows the held entry's state, not who settled it.
- How often the rule misses a contradiction (a paraphrase, an antonym, two words changed) or raises a false one (one
  word changed in an unrelated claim on the same key), and how often writers answer each way: 2.5 and 2.6.
- Whether a refusal costs more calls than it prevents (D7's refutation): 2.6.
- The read side's rebuild after each write grows with the store (65 ms at 5,000 entries): an index updated per record
  instead of rebuilt would remove it; that is 2.1's read side (J2's refutation watches it). Not timed on Colima's bind
  mount or on the real trial map.

DONE 2026-12-05T15:30:51Z
