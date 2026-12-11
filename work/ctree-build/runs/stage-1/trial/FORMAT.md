# The entry form of the hand-made store (piece 1.5, for 1.4)

`store.jsonl` holds one entry per line. Each line is one JSON object (UTF-8, LF line ends) with exactly the fields of
the landed `Entry` type, in this order: `id, kind, state, claim, body, places, body_only, handles, trace, not_when,
superseded_by`. The type is `ctree/lookup/iface.py` on `build` at 4027203c (piece 1.1a). Every line builds as an
`Entry` and passes its checks: kinds in `ENTRY_KINDS`, states in `STATES`, places repository-relative, handle kinds in
`HANDLE_KINDS`, and trace items as `Trace`.

To read a line, turn `handles` into (kind, value) pairs and `trace` into `Trace(path, hash, span)`. The other lists
become tuples.

Line references:

- **KS** = `04-knowledge-store/KNOWLEDGE-STORE-DESIGN-2026-11.md`
- **D** = `03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`
- **A** = `03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md`

All three are under `~/ctree-build/repo/handover/context-tree-build-2026-12-02/`.

The store has 33 entries. Section "What the store holds" at the end says why.

## Fields

| field | what it holds here | design line |
|---|---|---|
| `id` | `ks-<slug>-<6 hex>`, with `ks-s0-<slug>-…` for the 6 entries from stage 0. The 6 hex are the first 6 of the sha256 of the canonical JSON (keys sorted, no spaces) of `kind, claim, body, places, trace`. | KS 3.2 Identity (KS 235: "`entry_id`, human-readable: `ks-<slug>-<6 hex>`") |
| `kind` | One of the 7 `ENTRY_KINDS`. Here: 12 `ruling`, 10 `fact`, 6 `finding`, 2 `convention`, 2 `open_question`, 1 `decision`. A `fact` is a measured fact about the machine, a tool or the repository's data. The one trap in the repository (a slot clash in `score.py`) is written as a `fact`. | D3 point 2 (D 298); A S1 (A 239: the kind set widens to D3's kinds) |
| `state` | 31 `settled` and 2 `open` (the two open questions). | D3 point 4 (D 306); A S10 (A 248) |
| `claim` | The headline: one line in the writer's own words, which is what a hint shows. | D4 point 5 (D 398: "A headline is its writer's own line"); KS 3.2 Symptom `title` |
| `body` | The claim in a few plain sentences, delivered whole when the entry binds. It ends with:<br>- `Source (at 754be139): <path> line(s) …`;<br>- the witness (`Settled by the owner's word / a check that passed: <file:line>`);<br>- for a stage-0 entry, the session, call, need kind and tokens of the reread or repeated error.<br>No transcript text is quoted. | D3 point 2 (D 298: "the claim in a line or a few", "what it rests on, as pointers"); D5 point 1 (D 466: binding entries delivered whole) |
| `places` | Repository-relative place keys. A trailing `/` marks an area (a folder); there are no globs. See the choice for rulings below. | D3 point 3 (D 302: "the place path"); A S6 (A 244) |
| `body_only` | `true` for 27 entries and `false` for 6. See the choice below. | D4 point 2 (D 381: reach is exact; a claim that stays in a body reaches only its place) |
| `handles` | `[kind, value]` pairs. In all: 149 `ident`, 85 `prose`, 28 `action`, 9 `ctx`, 5 `doc_ref`, 2 `tmpl`.<br>- `ident`: the exact names the claim uses.<br>- `prose`: wordings a searcher would use.<br>- `action`: verb-object intents.<br>- `doc_ref`: `path#anchor`.<br>- `tmpl` and `ctx`: made with the lookup's own `template()` and `command_context()` (`counts.reader`), so they equal stage 0's replayed keys. | D3 point 3 (identifiers); KS 3.3 (KS 250 ff.: `tmpl`, `ctx`, `prose`, `ident`, `doc_ref`, `action`) |
| `trace` | `{path, hash, span}` items: what the entry rests on. See the trace choices below. | KS 3.5 (KS 283: `file_blob`, `symbol_span`); D4 point 3 (D 389: the check); A J7 (A 380) and J8 (A 407): footprints are the map's spans with content hashes |
| `not_when` | Discriminators for 5 entries, as whole phrases. The lookup caps an entry when the act's text contains one. | KS 3.3 `not_when` (a match caps the entry and shows the discriminator) |
| `superseded_by` | Always `null`. Nothing here replaces anything else. | D3 point 6 (D 315); D7 point 6 (D 612: originals stay) |

## Choices 1.1a left to 1.5

1. **Which places a ruling carries: the files and folders it names, not the file it is written in.**
   - Examples: "the kit stays untouched" carries `harness-kit/`, `.claude/hooks/` and `.claude/agents/`; "prereg.md is
     append-only" carries `kit-bench/prereg.md`.
   - The file where the ruling is written (mostly `STATE.md` or `PLAN.md`) goes into `trace` and into the body's
     Source line. It becomes a place only when the ruling governs that file itself. The step rules ("one step only",
     "close the step") govern `STATE.md`, so they carry it.
   - Every other entry carries the file or folder its claim is about.
2. **`body_only` is `true` for every ruling, and for every entry not placed on a code file.**
   - A ruling's reach is exactly what it names (D4 point 2), so it must not spread to the files that use a frozen
     script.
   - Markdown and data files have no users in the map, so the flag changes nothing for them.
   - It is `false` only for the 6 non-ruling entries placed on a script. Their claim bears on the script's users, so a
     caller of that script should reach them in one hop: `score-slot-clash`, `t-not-built`, `power-before-batch`,
     `judge-costs`, `s0-met-compare` and `s0-met-reported`.

## Trace choices (Rec applied on the user's instruction of 5 Dec; this replaces the old "blob plus line span" choice)

1. **A trace item is a span of the map wherever the map has a span for the cited lines.** `span` is the stable id that
   `maps.span_ids` gives, `path#kind:symbol` with `~k` for later spans of the same key. `hash` is the span's sha256.
   That gives 41 span items over 17 distinct spans.
   - Markdown, JSON and `.gitignore` have no grammar, so the map cuts them into 50-line windows (`maps/core.py`
     `PARSE`). For these files the ids and hashes were computed by mb-PARSE's own `parse_file` on the file at the
     base commit.
   - Python spans need tree-sitter, which exists only in the image, and this piece started no container. So the one
     Python span, `kit-bench/scripts/run.py#function:main` (lines 253–263, no decorators, no trailing comments), was
     computed with `ast` under mb-PARSE's rule: the function's rows joined by LF, then sha256. **1.6 should confirm it**
     on the trial clone's map; the snippet at the end does this for every span item.
2. **A whole-file trace (`span: null`, `hash` = the git blob id) is used only where the claim rests on the whole
   file.** That happens twice: `s0-met-compare` and `s0-met-reported`. Stage 0's item there is the whole script, read
   again.
3. **A non-ruling entry is never traced to a volatile doc.** `STATE.md` and `PLAN.md` change at every step, and so do
   their windows. NOTES-1.3 records the limit: windows shift when lines are inserted. Those items are dropped.
   - 7 entries end up with an **empty trace**: `t-arm-meaning`, `tables-verbatim`, `no-ai-scripts`,
     `score-slot-clash`, `uv-not-python3`, `step11-question` and `s0-zsh-glob-in-var`. Their sources were only
     `STATE.md` or `PLAN.md` notes, or a script header (module-level lines have no span).
   - An entry with an empty trace never goes stale by the check. The body's Source line still names where it came
     from.
4. **Rulings keep their trace to the windows of `STATE.md` and `PLAN.md`.**
   - When the session ticks step 11 or appends notes, those windows change. The ruling is then labelled
     `stale:<span>` and still binds (1.1a choice 12). That is the behaviour the design wants: a ruling is not about
     the state of the code.
   - The facts and findings traced to `prereg.md`, `tier2.md`, `tier3.md`, `pricing.json` or `run.py#main` go stale
     only if those spans change. None of them should change in the trial.

## Binding (computed by the lookup, never stored)

Binding follows 1.1a choice 12 and J9 step 4 (A 433). An entry binds for an act when all three hold:

- it is `settled`;
- the lookup brought it by place, area, reach or met-before;
- no label caps it. A `stale:` label caps every kind except `ruling`; `hint`, `open` and `not_when:` labels cap all
  kinds.

So all **31 settled entries can bind**; which ones do depends on the act. 12 of them are rulings, which still bind when
stale. 15 are rulings, decisions or conventions, the kinds D5 point 1 names; that is the count of 15 that 1.4 reported.
**8 entries have an act check** in BINDING.md, meaning a program can tell an act against them.

Met-before: `tmpl` "Traceback (most recent call last):" is held by two entries (`s0-zsh-glob-in-var` and
`uv-not-python3`). The lookup treats a template held by several entries as ambiguous, so neither is met-before; both
come back as plain candidates. That is deliberate, because this template matches any Python traceback.

## Not carried (KS or D fields that `Entry` lacks)

| design field | where it went |
|---|---|
| KS 3.2 `content_sha`, entry versions, revision base | not carried. The id's hex is a content hash, but there is one version per entry. |
| KS 3.2 kinds `defect, trap, do_not_apply, open_defect, rule_without_case`; `root_cause_id` | not carried. The one trap is a `fact`; no do-not-apply entry is needed. |
| KS 3.2 Symptom `symptom_meaning`, `misleading` | not carried |
| KS 3.2 Diagnosis (`cause`, `manifestation_conditions`, `diagnosis_path`) and Fix (`fix`, `fix_kind`, `fix_commit`) | not carried (none of these entries is a defect with a fix) |
| KS 3.2 Negative results, Validity (`applies_while`, `facets`), Links (`refs`) | not carried. Sources are named in `body`. |
| KS 3.2 Status counters, Cost, Provenance | not carried (hand-made: the writer is piece 1.5, the date 5 Dec 2026, and the cost unknown) |
| KS 3.3 `sig` handle; each handle's `recipe_version` and raw text; the `tmpl` `ambiguous` flag | not carried. 1.1a works out ambiguity from the number of hits. |
| KS 3.4 checks, controls and preconditions, and my earlier `act_check` | not carried in the entry. The act checks are in BINDING.md, keyed by entry id. |
| KS 3.5 provenance tier of each footprint item | not carried |
| D3 point 3 episode key (job, session, order) | not carried. Stage-0 entries name the session and call in `body`. |
| D7 point 3 witness | not carried as a field. It is written in `body`. |
| my earlier `reach` globs and `refines` | not carried. `places` (areas end in `/`) and `body_only` replace reach; `superseded_by` replaces refines. |

## What the store holds, and why 33

- **27 entries from the repository** at 754be139: the owner's rulings in `STATE.md` (start prompt and notes),
  `PLAN.md`, `prereg.md` and `AGENTS.md`; the measured results in `results/tier2.md` and `tier3.md`; and facts about
  the scripts and prices.
- **6 entries from stage 0**: every counted need in session 8e4e12e3 (rereads of `prereg.md`, `tier3.md`, `tier2.md`,
  `compare.py` and `reported.py`, and the repeated zsh-glob traceback).
- The store is cut to what step 11 can meet: deciding tier 4, writing `results/tier4.md`, closing the step in
  `STATE.md`, and the scripts the session reads or runs. Rulings and facts about other steps (the report, the
  explainer page, bank tasks) are left out.

## Check for 1.6 (run in the image, on the trial clone's map at the base)

```python
import json, sqlite3
from maps import map_at, span_ids
m = dict(span_ids(sqlite3.connect(map_at(CLONE, "754be139db3b090d490a18f7136eb29bac5b78e6"))).values())
bad = [(e["id"], t["span"]) for e in map(json.loads, open("store.jsonl")) for t in e["trace"]
       if t["span"] and m.get(t["span"]) != t["hash"]]
print(bad or "all span traces match")
```
