# Frame for the kit system design (designer session 8e44d724, 1 December 2026)

Written before any part is designed. It fixes what the parts must agree on: the classes of codebase, the promise per
class, the objects and what each part hands the others, which cases each part owns, and the output formats the check
script reads. Inside these interfaces each part designs freely. A part that finds an interface wrong says so in the
first section of its file, with the reason and the source passage, and designs to the interface it argues for; it does
not work round it silently. The brief (`research-tree/build/briefs/KIT-DESIGN.md`) and the owner's words in its
section 1 outrank this file. Settled and not argued again: brief section 4.

## 1. Classes of codebase

Three independent axes. Every promise is stated per cell; the weakest cell (C0, F0, A0) is a codebase with no tests,
in a language the kit cannot parse, with no model.

| axis | level | what the kit has |
|---|---|---|
| check (repair 5) | C0 | no runnable check |
| | C1 | one command that passes or fails on a tree (a build, a type check, a suite with no per-test output) |
| | C2 | per-test results with ids |
| | C3 | per-test results with ids and pinned specifications (test files, fixtures and discovery configuration hashed) |
| code facts (layer 2) | F0 | no parser for the language |
| | F1 | symbols: definitions, references, imports, calls, per file and per symbol (approximate where the language is dynamic) |
| | F2 | F1 plus which tests reach which code (static or measured; P3 decides how, and how sound) |
| model (layer 3) | A0 | none |
| | A1 | an adviser, run on the card or the processor, no tokens at use |

The check's service (duration S, how many runs at once c, whether it can run a subset) is measured in the job, not
assumed; until measured the cautious prior applies (P1 names it).

## 2. The promise per class (targets; each part makes its share exact or says why it cannot)

**Safety, every class.** Nothing becomes lasting except at the one commit point: publishing to the job's line, closing
an item, changing an obligation, authorising model redo, reporting an outcome done. A lasting change happens only for
the head of the queue, judged against the published line and the current obligations. Sessions read only published
trees. The owner's line receives the job's result once, at the close (P2 decides the form).
- C0: no outcome is reported verified. Parallel landings only where the code facts show the read and write sets of
  the actual changes disjoint (F1 or better); with F0 the kit runs one session and says so. P1 and P3 decide whether
  C0 splits at all.
- C1: every published tree passed the command on that exact tree.
- C2: every obligation passed on the exact published tree; observations are three-valued (passed, failed, unknown).
- C3: as C2, on pinned specifications; changing a test is a declared landing of its own kind.

**Cost, every class.** Total spend at most (1 + α)·U + E, where U is the item work one session would also do and E a
fixed allowance per job, true by enforcement (the account, section 4), for any start cost, rate of clashes or
codebase. Time at most the holder's own path plus waits that are named and bounded (P1 names them). With no model and
no code facts the kit keeps both; it gains with each.

**Regime.** Before any split the kit computes, from the start cost, the check's service, the workers and the work
seen, whether a split can gain. Outside the regime it runs as one session and the report says so.

**Speed.** Per class of job, against one session and against stock Claude Code, from P1's time model, each term
marked measured, assumed or `count first`.

## 3. Objects and hand-offs

| object | defined by | what it is | read by |
|---|---|---|---|
| job | P2 | request text, base tree M0, the check (level, command, measured service), facts level, model presence, state | all |
| item | P1 (what), P2 (states) | unit of work with precedence: id, text, origin (a list given, an admitted plan, a blind split), targets typed as `none`, a set of (test id, specification hash), or `new tests` (a registration), predecessors | P2, P3, P4 |
| batch | P1 | the items one session holds; its start is charged; granularity lives here and only here | P2 |
| landing | P2 | the smallest run of a session's commits valid alone, normally one item; queued as soon as it exists | P1 (time model) |
| attempt | P2 | one session's work on a batch, with a generation; every result carries (job, item, attempt, queue generation, ordered prefix, tree hash, environment, check specification) | P1 (account) |
| observation, obligation | P2 | per-test results under that key; obligations judged only at the head | P1 |
| account | P1 (rules, parameters), P2 (encodes as machine state) | section 4 | P2 |
| facts query | P3 | `nbhd(item)`: the code around an item (for the brief and for separability); `rw(diff, tree)`: the symbols a change reads and writes; `reach(symbols)`: the tests that can reach them; `size(item)`: how much code it touches. Each answer carries its soundness (sound, approximate, unknown); `unknown` is treated as "touches everything" | P1, P2 |
| advice | P4 | `files(text)`: ranked files for an item's or an error's text; a size estimate. Used only to form batches and order items (P1), write a session's brief, order tests. Never decides what lands, the obligations, the account or a stop | P1, P2 |

The interference check at the commit point (a change that alters a symbol another landed change reads is checked or
re-read; the read-set check git's merge does not make) is P2's transition on P3's `rw`. Whether it is sound, and for
which languages, is P3's.

## 4. The account (repair 2, settled; P1 sets its parameters, P2 encodes it)

- One account per job, kept by the program. Unit and clock: P1 decides (tokens counted as input + cache creation +
  cache read + output once per message id, and elapsed time; the record's counted-versus-fresh question, Fa C5, is
  P1's).
- Credit only from item work one session would also do. A session's start and reading, a redo, a restart, a
  discarded attempt, a plan call, a re-check caused by parallel work: each is charged at its real amount and reserved
  before it starts at a cautious estimate; an overrun is charged too and bounded by a per-call ceiling.
- A start the balance cannot pay does not happen; its items stay with the holder or go back to it.
- The holder never stops except on the owner's stop or the close, and takes back what a helper has not finished
  within its reservation.
- Work later discarded is charged back.

## 5. Who owns which cases (brief section 7)

| part | repairs | X cases it must make true by structure |
|---|---|---|
| P1 | 1, 2, 4, 7, section 8 | X10, X11, X12, X14, X15 (with P2), X21, X22, X23, X24 (with P2) |
| P2 | 3, 5, 6 | X01 to X09, X13, X15, X16 to X20, X24; and encodes the account so that X10, X11, X12, X14, X21, X22 are cases of its checker |
| P3 | layer 2 (section 7 of the merged list) | the interference check and test selection P2 uses; the separability P1 uses |
| P4 | layer 3 (section 6) | none of the safety cases; R8 |

## 6. Formats the check script reads

- P2's checker: `node research-tree/build/units/kit-design/machine/check-machine.mjs` prints, for every named case,
  one line `PASS Xnn <a few words>` or `FAIL Xnn <a few words>` (also `PASS S3 ...` and the like for the structural
  properties it checks), then `ALL PASS <cases> cases, <states> states` or `FAILED`, and exits 0 only if all pass.
- Each part file: a first section "Hands to the others" (what it gives, in the terms of section 3); then its
  decisions, each with the alternatives, what rules each out, the choice, why, what it rests on (a passage of a source
  by page, an entry `N x.y` or `D x.y` of the learning files, a record path, `assumption` or `count first: <what>`)
  and what would refute it. Notes beside it quote page and passage. Numbering, so the parts integrate without
  renumbering: P1 uses D1 to D19, P2 D20 to D39, P3 D40 to D49, P4 M1 to M9.
- Fetched texts: `C:\Users\User\Documents\projects\research-runs\kit-design-2026-12-01\F1\` and `...\F2\`, each with
  a list `sources-F1.md` or `sources-F2.md` in this folder (source, size, licence where stated, what to read).
