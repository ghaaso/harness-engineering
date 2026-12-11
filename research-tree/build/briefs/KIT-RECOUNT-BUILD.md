# The recount's programs: what is built, the two file formats, the readings and the checks (build brief, 10 December 2026)

Written by session 098f62e2, the designer of the positions solution, for five helpers. His words are in
`research-tree/build/KIT-POSITIONS-STATE.md`, section "The recount: getting the counting programs ready"; they outrank
this file. The design it carries: `docs/program/hypotheses/KIT-POSITIONS-HYPOTHESIS-2026-12-10.md` (D155 to D164) and
`docs/program/hypotheses/KIT-POSITIONS-RECHECK-2026-12-10.md` (D165 to D173). The mechanisms: notes sections 7 and 8 of
`docs/program/learning/MECHANISMS-GRAPH-THEORY.md` (calls, pointers, effects), read by this session from the sources.

**Standing.** A build of a measuring program. No model writes or judges code in it. Nothing here is a result. The
recount of the 900 changes is not part of this build: it waits for the owner's decision.

## 1. What the programs must answer, and why the first count's cannot

The first count (`research-tree/build/units/kit-positions/COUNT.md`) cut each past change into connected pieces and
bounded the gain by one over the largest piece's share. It linked every call into a changed body. The design does
neither: a reader of a place whose outline is unchanged does not depend on it; a changed outline is written once, first,
in the template, and its readers read that entry; only a read of a body orders two places; only a circle of such reads
is one island. The recount has to compute the design's own cut on the same 900 changes, in two readings (optimistic and
safe), with every link traceable to the rule and the evidence that made it, and every rule a switch.

Scoring, fixed before any run (per change; then the spread over changes, all places and code places only, as the first
count reports them):

- like with like: one over the largest piece's share on the first count's graph (must reproduce its figures);
- the design's bound: T = lines of template entries (serial, written first), W = lines of the other places, D = the
  heaviest chain of body reads in lines (a ring counted whole). Bound without a lane limit: (T + W) / (T + D). With p
  lanes: best case (T + W) / (T + max(W/p, D)), greedy (T + W) / (T + W/p + D), for p = 4 and p = 50. The same in
  places for lines (one request a place).
- beside them: T's share of all lines, the width in lanes, rings and their smallest opening set, the width of the
  decomposition, counts of what could not be attributed.

## 2. Where things are; what is not touched

- Sandbox: `C:\Users\User\Documents\projects\kit-sandbox` (own git, no remote). Codebases:
  `C:\Users\User\Documents\projects\kit-sandbox-codebases\` (black, hono, core; working copies under `_wt`).
- The first count's programs in `scripts/` are **not changed**: `lib/places.mjs` (places, `parseFile`, `ownerAt`),
  `lib/git.mjs` (`computeChange`), `lib/scip.mjs`, `lib/graph.mjs`, `analyse.mjs`, `index-states.mjs`. Its kept data:
  `runs/<name>/selected.json`, `results.jsonl`, `detail.jsonl`, `occ/<sha>.json` (the indexer's uses for the touched
  files at the state before the change: `files[path] = [[startLine, startCol, endLine, endCol, symId, roles], ...]`,
  `syms[symId]`, `defNames`).
- New code only under `scripts/v2/`; new data only under `runs2/`. Tests run with `node --test`. Node 24 is on the
  path; Python is not; no container. Nothing is installed except the one parser of section 6.
- Places stay exactly as `lib/places.mjs` makes them (same keys, same parts): the recount must be comparable with the
  first count place for place.

## 3. The model the programs carry

A **place** is a node: a body, a signature (face), a type's own text (shape), a list entry, a test block, a settings
key, a new, deleted or renamed definition. A touched place reads other touched places. Every read is typed:

- **outline read**: the reader needs the target's name, parameters, types, fields. If the job changes that outline, the
  head writes the new one into the template first and the reader reads the entry. No order between the two places. Cost:
  the entry's lines are serial.
- **body read**: the reader needs the target's new body. This orders reader after target; a circle is one island. A
  read of a body arises only where (1) the outline is thin (parameters or result without declared types), (2)
  inheritance ties the two bodies, (3) the outline is computed from the body (a result type the compiler infers), (4)
  the reader is a test. Otherwise a call into a changed body with an unchanged outline is no dependence (D157, D162 (5)).
- **state read**: reader and target meet at a shared location (a module-level variable, a field). If the location has a
  declared type, its declaration is the contract and a changed writer is no dependence; if it has none, the reader
  depends on the changed writer's body, and two changed writers tie.
- **effect** (D173): what shared locations a body may read or write, its calls included, is part of its outline. A
  changed body whose effect differs before and after costs one template line.

Soundness direction for everything the programs cannot resolve (D158, D172; SPA lines 6264 to 6265, 7176 to 7177): a
doubt is a link in the safe reading, never the absence of one. What cannot be attributed at all is counted and printed,
never silently dropped.

## 4. Format F1: the facts of one file at one state

Produced by `scripts/v2/facts-ts.mjs` and `scripts/v2/facts-py.mjs`, each exporting
`factsOf(file, text, occs, syms)` where `occs` is the indexer's list for that file in the `occ` form above (or null)
and `syms` its symbol table. Offsets are character offsets into `text`.

```
{ v: 1, file, lang: "ts" | "py", parseErrors: <count of error nodes>,
  defs: { "<key>": {                       // one per definition lib/places.mjs finds, same key
      kind, name, owner: "<class key>" | null, s, e, faceS, faceE, bodyS, bodyE,   // null where the part is absent
      params: [ { name, typed, hasDefault, rest: false | "args" | "kwargs" } ],     // self, cls, this left out
      minArgs, maxArgs,                    // positional; maxArgs null when a rest parameter takes any number
      kwOnly: [names],                     // Python keyword-only parameters
      returnDeclared,                      // a written result type (TS: also true when the declaring const has a type)
      decorators: [text], bases: [ { name, sym } ],    // bases for classes and interfaces
      fields: [ { name, typed, s, e } ],   // declared fields of a class, interface or type
      accessor: "get" | "set" | null, exported } },
  uses: [ {                                // every identifier in expression or type position inside a definition's text
      off, end, name, sym,                 // sym: the indexer's symbol at exactly this range, else null
      key, part,                           // the place that holds it, from ownerAt() of lib/places.mjs
      role,                                // call | new | read | write | rw | mut | ref | type | decor | base | def | param | other
      via: "bare" | "member", recv,        // recv: den of the receiver, for member uses
      argc, kw: [names], spread, args: [den],   // for call and new
      store } ],                           // for write, rw, mut: assign | aug | update | destructure | del | loopvar | with | subscript
  locals: { "<key>": { "<name>": [den] } } }   // per definition: what each local may denote
```

Roles. `call`: the name is the callee (`a.b.c(x)`: the use on `c`, via member, recv = den of `a.b`). `new`: a
construction (TS `new C(...)`; Python a call whose symbol is a type). `ref`: a function, method or class used as a
value, not called (passed, assigned, returned, stored): the address-taken set. `read`, `write`, `rw`: a variable or a
member read, assigned, or both (`+=`, `++`). `mut`: the contents of what the name denotes are written without the name
being assigned (`x[k] = v`, `del x[k]`, `x.f[k] = v` gives a `mut` on `f`). A method call is a `call`; whether it may
mutate its receiver is decided later. `type`: a type position. `decor`, `base`: in a decorator, in a list of bases.

Den (what an expression may denote; flow-insensitive, never guessed):
`{k:"this"}` | `{k:"param", i}` | `{k:"sym", sym}` (a name the indexer resolves to a non-local symbol) |
`{k:"local", name}` | `{k:"member", name, sym, of: den}` (depth at most 3) | `{k:"call"}` | `{k:"fresh"}` (a literal,
a construction, a comprehension, a function expression) | `{k:"other"}`. `locals` lists, for each local of a
definition's own text (nested function expressions included, their parameters as `{k:"other"}`), the den of every
expression assigned to it.

The text of a nested function expression belongs to the definition that holds it (as in `lib/places.mjs`): free
variables read or written inside a nested abstraction count for the enclosing one (SPA lines 6779 to 6789).

Two invariants the facts programs must hold, each with a test: (a) every occurrence the indexer reports inside a
definition's text appears as exactly one use with that `sym`; (b) every identifier node of the syntax tree in an
expression or type position inside a definition's text appears as a use (with `sym` null where the indexer has none).

## 5. Format R1: the record of one change

Produced by `scripts/v2/rules.mjs`: `buildState(factsByPath)` makes the tables of one state;
`recordOf({ sha, name, date, subject, places, oldState, newState })` gives one record. `places` are those of
`computeChange` and `applyRenames`, as `analyse.mjs` prepares them. The record holds **facts and candidate links, no
policy**: which links count is decided by a reading in `measures.mjs`.

```
{ v: 1, sha, name, date, subject,
  nodes: [ { i, id, file, key, kind, part, defKind, test, conf, add, rem,
             faceAdd, bodyAdd,             // for a new definition: its added lines split by face and body
             outline: { thinAny, thinAll, returnInferred, decorated, overrides, overridden, hasBases },
             effChanged: [b0, b1, b2, b3, b4] } ],   // per effect level: does the closed effect differ old against new
  links: [ { u, v,                         // reader place, target place
             kind,                         // call | new | type | field | data | list | conf | inherit | test
             part: "outline" | "body" | "state",
             how: 0 | 1 | 2,               // 0 the indexer resolved it; 1 by the class hierarchy; 2 by a floor
             floor: null | "name-arity" | "address-taken" | "field-name" | "text",
             eff: null | 0..4,             // for links that exist only through closed effects: the lowest level that gives them
             viaThis, hier: "same" | "up" | "down" | null, direct,     // direct: for test links, a call in the test's own text
             thinState, ww,                // data links: the location has no declared type; both places write it
             sym, loc, state: "new" | "old", at: [file, line] } ],     // one witness use
  unknown: { mutUnknown, unresolvedCalls, unresolvedNoTarget, parseErrors, filesNoIndex } }
```

Rules for the links, from the **new** state's uses of each touched place (the text the hand would write); the **old**
state's uses only for links into a deleted definition (`state: "old"`, an outline read: its reader must stop using it):

1. **Call targets** of a `call` or `new` use. Level 0: the definition of `sym` when it is in the project. Level 1: for
   a method, also every method of that name in a class under the target's class by the bases (SPA lines 7121 to 7131).
   Level 2, where `sym` is null or resolves to a local or a parameter: by member, every project method or
   function-valued field of that name whose `minArgs..maxArgs` takes `argc`; by bare name of an unresolved global, every
   project function of that name that fits; by a local or parameter holding a function, every project function in the
   address-taken set that fits ("any function with the right number of arguments", SPA lines 6566 to 6568). A symbol
   with no definition in the project is external: no target.
   **Added 10 December, after the builds started (sent to the rules unit):** a `ref` use of a project function,
   method or class (its name used as a value: passed, stored, returned) is a possible call of it by the place that
   holds the use. It gives the same links as a call, with `ref: true`, and from effects level 1 the holder's closed
   effect includes the referenced definition's. Without this a named function handed to a library as a callback has
   no caller.
2. A use that reaches a touched definition gives one link per touched place of it: to its face, new, deleted, renamed
   or shape place with `part: "outline"`; to its body place with `part: "body"`. A member use resolved to a field of a
   touched shape gives a `field` link to that shape (`loc` = the field), outline. A `type` use gives a `type` link,
   outline.
3. **Inheritance.** Two touched methods of the same name in classes of one hierarchy: `inherit` links both ways, body.
   A call by `this`, `self` or `super` carries `viaThis` and `hier`.
4. **Tests.** A touched place in a test file or of kind test: a `test` link, body, to every touched body it calls
   (`direct`) or reaches through project calls at that `how` level.
5. **Effects.** Direct effect of a definition at a state: R or W of a location for each `read`, `write`, `rw`, `mut`
   use on a module-level symbol or a member (a field by `sym`, else by name: field-based, SPA lines 7345 to 7347);
   contents written through a receiver or argument follow its den: a symbol or member gives W of that location, a
   parameter gives "writes parameter i" (instantiated at each caller from `args`, NN lines 487 to 526), fresh is
   masked (NN lines 563 to 566), a local resolves through `locals`, anything else adds one to `mutUnknown`.
   Levels: 0 = direct effects and level-0 calls; 1 = with level-1 targets; 2 = with level-2 targets; 3 = also: a
   member call with no project target may write its receiver, and a shared location passed to a call with no project
   target may be written, each unless the callee's name is in the fixed list of read-only names kept in one constant
   per language; 4 = level 3 without those lists. Closed effect: the least fixed point over the calls (NN lines 394 to
   403; 867 to 871). `effChanged[k]` compares the closed effect of a touched body before and after.
6. **Data links.** For a location L: a touched place whose new text reads or writes L (directly: `eff` null; only
   through its closed effect at level k: `eff: k`) links to every other touched body that writes L, `part: "state"`,
   with `thinState` and `ww`. A use of L by a touched place when L's own declaration is a touched place: outline.
7. Entries of one list and a reader of a list, and a settings key named in code, are emitted as the first count emits
   them (`list`, `conf`), so its reading can be reproduced; the design's readings treat them as outline reads.

## 6. The units

| unit | kind, model | builds | deliverable |
|---|---|---|---|
| measures | build, Sonnet | `measures.mjs`: `READINGS`, `measure(record, reading)`, the tables, the table of what each switch moves; `regress.mjs` | `scripts/v2/measures.mjs` |
| TypeScript facts | build-invariant, Opus | F1 for TypeScript and JavaScript from the compiler's syntax tree (`tools/node_modules/typescript`) | `scripts/v2/facts-ts.mjs` |
| Python facts | build-invariant, Opus | F1 for Python from a real syntax tree | `scripts/v2/facts-py.mjs` |
| links and rules | build-invariant, Opus | `buildState`, `recordOf` of section 5 | `scripts/v2/rules.mjs` |
| join and dry run | run, Sonnet | started when the four are in: the index of both states with all files' uses, the driver, the end-to-end cases, the checks of section 9 | `runs2/READY.md` |

**measures.** Input: R1 lines. A reading is an object of thresholds and switches:

| reading | trustOutline | how at most | thin | computed | inherit | tests | effects level | thin state | trust typed state |
|---|---|---|---|---|---|---|---|---|---|
| count1 | off (every link a dependence, undirected pieces) | 0 | - | - | - | - | off | - | off |
| optimistic | on | 0 | all | off | on | direct | off | off | on |
| safe | on | 2 | any | on | on | reach | 3 | on | on |
| paranoid | on | 2 | any | on | on | reach | 4 | on | off |

Policy under a reading with trustOutline on. A link above the `how` threshold, or with `eff` above the effects level,
does not exist. An outline link makes its target an entry. A body link of kind call or new is a dependence when
`thin` holds for the target (`any`: `thinAny`; `all`: `thinAll`), or `computed` and `returnInferred`, or `inherit`
and `viaThis` and (`hier` is not "same" or the target is overridden); an `inherit` link when `inherit`; a `test` link
when tests is `reach`, or `direct` and the link is direct. A body link or a state link that is no dependence makes a one-line effect
entry when the effects level is k and the target's `effChanged[k]`. A state link is a dependence when "trust typed
state" is off, or "thin state" is on and `thinState`; `ww` links tie both ways.
Entries: a face, shape, settings key, deleted or renamed place that is an entry leaves the parallel work, its
`max(1, add)` lines go to T; a new definition that is an entry gives `max(1, faceAdd)` to T and keeps `bodyAdd` as
its work. Lines of a place: `max(1, add)`, as in the first count.
Computed per change and reading, for all places and for code places only (no test, no settings): T, W, D (heaviest
path over the condensation of the dependences, a ring's weight the sum of its places), the bounds of section 1 in
lines and in places, pieces and one over (T + largest piece) share, the width in lanes (largest set of places no two
ordered: nodes less a largest matching over the transitive closure), rings (count, sizes, smallest set of places
whose removal leaves no circle: exact up to 20 places a ring), the width of the decomposition of the undirected graph
with and without the entries' links (exact up to 9 places, else by smallest degree first, marked), counts of entries
by kind. `count1` uses the first count's own measures from `lib/graph.mjs`.
The table of what each switch moves: from `safe`, each switch set alone to its `optimistic` value, and from
`optimistic` each alone to its `safe` value; medians and the share of changes at 2, 4 and 8 times or more.
`regress.mjs`: turns `runs/<name>/detail.jsonl` into R1 lines (`how: 0`, body or outline by the kind of the target
place) and shows that `count1` gives `results.jsonl`'s base figures again. Unit tests on hand graphs with known
answers: a path, a star, a circle, two circles sharing a place, a grid.

**TypeScript facts** and **Python facts.** Read sections 4 and 7.1 to 7.9 of the notes. Take definitions, keys, parts
and `ownerAt` from `lib/places.mjs` (`parseFile`); add the outline facts by finding the syntax node at each
definition; walk every definition's text for uses and locals. Tests: one small source per construct with the expected
uses written beside it (calls by name, by member, by optional chain, constructions, a function passed as a value,
assignments by every form the language has, destructuring, augmented and update forms, deletion, subscript stores,
loop and with targets, decorators, bases, declared and inferred result types, typed and untyped parameters, defaults,
rest parameters, keyword arguments, nested function expressions writing an outer variable, getters and setters); the
two invariants of section 4 on the kept `occ` files: 60 changes a codebase, each touched file's text at the state
before the change (`git show <sha>^:<path>`), with the counts printed.
Python parser: one package from the npm registry that is pure JavaScript or WebAssembly, runs no install script,
is under 5 MB with its dependencies and gives a full syntax tree with positions for current Python (match
statements, type hints, f-strings). First choice `@lezer/python`; second `web-tree-sitter` with a Python grammar.
Before fetching: write its name, version, source, unpacked size and licence into the hand-back file; install into
`tools/` with `--ignore-scripts`. If no candidate parses 99 % of black's files without error nodes, stop and say so.

**links and rules.** Read section 5 and the notes' sections 7 and 8. Tests on hand-written F1 objects, one per rule
and level: a resolved call; dispatch through a base type (level 1); a member call on an untyped receiver and a call
of a function held in a parameter (level 2, both floors, arity respected); a field by name; a write inside a helper
reached through a call (closed effect); "writes parameter i" instantiated at two callers with different arguments;
masking of a fresh object; a local that aliases a field; an unknown receiver counted in `mutUnknown`; a changed body
with equal and with different closed effect; a deleted definition still used by a touched place's old text; a new
name used by another place; an override pair; a test reaching a body through one intermediate call.

**join and dry run.** Section 9.

## 7. The end-to-end cases and what each must give

Each case is a tiny project with two commits (before, after) in TypeScript and, where the construct exists, in
Python, indexed by the real indexers. Places A and B are both changed by the second commit unless said otherwise.

| case | optimistic | safe |
|---|---|---|
| A calls B; B's body changes, its typed signature does not | no dependence, no entry | the same |
| the same, B's signature changes | entry for B's face; no dependence | the same |
| the same, B has an untyped parameter | no dependence | A after B |
| the same, B's result type is inferred (TypeScript) | no dependence | A after B |
| A calls `x.m()` on an untyped receiver; a changed method `m` exists | no link | A after `m` or entry, by `m`'s outline; `how` 2 |
| A calls through a base type; a changed override exists in a subclass | no link | link to the override, `how` 1 |
| A receives a function in a parameter and calls it; changed B is passed somewhere as a value | no link | link to B, `how` 2, address-taken |
| B's new body newly calls unchanged helper H, which writes typed field F; A reads F | no dependence, no entry | effect entry for B (one line); no dependence |
| the same, F has no declared type | no dependence | A after B (state, through the closed effect) |
| A and B both assign untyped module variable V | no dependence | A and B tied (`ww`) |
| B appends to a list held in a typed field; A reads the field | no dependence | no dependence; the write is in B's effect |
| B mutates an object it got from a call (unknown origin) | nothing | nothing; `mutUnknown` is 1 |
| a new function N is added and A's new text calls it | entry for N's face; no dependence | the same |
| A's old text calls D; the change deletes D | entry (one line) | the same |
| a touched test calls changed body B | test after B | the same |
| a touched test calls unchanged U, which calls changed B | no dependence | test after B |
| override pair, both bodies changed | tied | tied |
| A calls B and B calls A, both with untyped parameters and a written result type, both changed | no dependence | one ring of two; smallest opening set 1 |

## 8. Traceability

Every R1 link carries the witness use (`at`), the level (`how`, `floor`, `eff`) and the facts the policy reads; every
record is kept in `runs2/<name>/records.jsonl`; `measures.mjs --explain <sha> --reading <name>` prints, for one
change, its places, the links that count under the reading with the clause of the policy that made each count, the
entries, the heaviest chain and the rings. The switch table of section 6 says what each rule moves over all changes.

## 9. Ready means (the join unit checks these and writes `runs2/READY.md`, the done line last)

1. All unit tests of the four programs pass (`node --test scripts/v2/*.test.mjs`; a directory argument fails on Node 24).
2. Every row of section 7 gives the stated answer in both readings, in each language that has the construct.
3. The floor against the compiler: over the three codebases at their newest state, for every call the indexer
   resolved to a project definition, the level-2 candidates for that call (computed as if it were unresolved) hold the
   resolved target. Printed: calls checked, misses, each miss with its file and line. Ready needs zero misses, or each
   miss traced to a named construct and that construct handled.
4. The invariants of section 4 hold on all project files at the newest state of each codebase (counts printed).
5. `regress.mjs` reproduces the first count's base figures for all 900 changes (median bound and the shares at 2, 4
   and 8 times, per codebase).
6. A dry run on 90 changes (the first 30 of each `selected.json`): both states indexed with all files' uses, facts,
   records, measures, the tables and the switch table, with wall time per change split by stage (indexer, facts, rules, measures) and disk used, and the estimate for
   900 from them.
7. `--explain` works on three changes of the dry run.
8. The comparison with real runs (section 11): at the newest state of each codebase, every project function that ran
   in a test file is inside the level-2 static reach of that test file (its own text and the top-level code of every
   module it imports, transitively); for Python, every observed pair of caller and callee is a level-2 call target or
   a `ref` link. Printed: test files, functions that ran, misses with file and line grouped by construct; pairs
   checked, misses. Ready needs every miss traced to a named construct, and the constructs the programs cannot see
   (names built at run time, reflection, patching in tests) listed as opaque with their counts.
9. What the indexers left unresolved, per codebase at the newest state: the share of identifier uses with no symbol,
   of call uses with no symbol, and of project files with no record.

The numbers of the dry run are a check that the programs run, not a result: `READY.md` prints them under that heading.

## 10. For every helper

- Your first line of work: read this file, then only the files your unit names. Write nothing outside `scripts/v2/`,
  `runs2/` and (the Python unit) `tools/` in the sandbox. Do not edit the first count's files.
- Hand back through `scripts/v2/HANDBACK-<unit>.md`: what was built, the exported names and their shapes as built,
  every departure from this brief with its reason, what is not done, the tests' last output; the line `DONE` last.
  Your reply to the session that started you: under 2 K tokens.
- Where this brief is silent or cannot be met as written, take the choice that keeps the safe reading from missing a
  link, write it in the hand-back, and go on. Do not ask.
- Shell calls under 240 s; anything longer in the background with a log. No web search; the one registry fetch of the
  Python unit is the only outside request, and it names nothing of this project.
- Commit your own files in the sandbox's git by path when your tests pass (`git add scripts/v2/<yours>`,
  `git commit -m ... -- scripts/v2/<yours>`); never in the harness repository.
- No second opinion on your own work, no extra documents. Stop at your token limit and say where you are.

## 11. The comparison with real runs (added 10 December 2026 on the owner's yes)

Purpose: the one check that does not rest on the indexers. What really runs when the codebases' own tests run must be
inside what the safe reading says can run. It also gives, for real, the table of which tests reach which places
(the design's test side).

**The traces unit** (build, Sonnet; needs none of the four programs). At the newest state of each codebase, in
containers:

- for each test file (and each test, where the tool gives it) the project functions that ran. TypeScript: the
  engine's own precise function coverage, one test file at a time (the test runner's v8 coverage, or the variable
  `NODE_V8_COVERAGE` with one run a test file). Python: coverage.py with a dynamic context per test;
- Python also: every observed pair of caller and callee among project functions, with the file and line of the call
  (`sys.monitoring` or `sys.setprofile`);
- TypeScript pairs only if they can be had exactly and cheaply; otherwise not done, and said so.

Output under `runs2/real/<name>/`: `ran.jsonl`, one line a test file or test:
`{ test: { file, name }, ran: [[file, startLine, startCol, name], ...] }`; for Python `pairs.jsonl`, one line a
distinct pair: `{ caller: [file, line, name], callee: [file, line, name], at: [file, line] }`; `RUN.md`: the commit,
the commands, tests run, passed, failed and skipped, the time, what could not be run and why. Lines and columns are
those of the source files at that commit.

Rules for it. Containers only: images and dependencies are fetched while an image is built; the tests run with the
network off (`--network none`). Before every fetch its name, source and size go into the hand-back file; all fetches
together stay under 4 GB. Free disk is read first: under 15 GB free, stop. If the container engine is not running,
start its desktop program; if it fails on the stale secrets socket, apply the one remedy of the memory note
`reference-docker-secrets-engine-stale-socket.md`; never a factory reset, never a reinstall; if it still does not
run, stop and say so. Test suites that need a browser are left out, and the variable that stops a browser download
is set. A failing or skipped test is recorded, not mended. Nothing of the codebases is changed outside the container.
