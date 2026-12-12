# tools/route: the route by hand (step 5 of ROAD.md)

For a job the gate sends down the route: a head plans units, units run side by side, each unit is landed when it ends,
then one whole check. Node 18 or later, git and docker; nothing to install. Each tool prints its usage with no arguments.

| tool | usage | does |
|---|---|---|
| `unit-prompt.mjs` | `node unit-prompt.mjs <PLAN.json> <UNITS.json> <unit id> <request file> <out prompt file>` | a unit's prompt: its places, its borders, the plan's entries that touch it |
| `land.mjs` | `node land.mjs <job> <accepted folder> <unit folder> <unit id> '<test command>' [--units UNITS.json]` | applies a unit's change to the accepted copy, runs the tests that reach it, says LANDED, UNDONE or STOPPED |
| `clock.mjs` | `node clock.mjs --head f --unit f ... --land dir ... --check s [--mend f]` | the route's clock from the run records |

## Order

1. Head plan: three heads as in `../split/README.md`; take one plan that passes `validate-plan.mjs`. Count it with
   `../formula/count-plan.mjs`: its groups at the floor of 45 counted places give the sizes of the units. It does not list
   which places are in a group, so you write `UNITS.json` (the form is in the usage of `unit-prompt.mjs`): each place of
   the plan in exactly one unit, units that keep ties together, a `write_set` of path patterns for each. That choice
   is yours; the tool refuses a place in two units or in none.
2. Prompts: `unit-prompt.mjs` once per unit. Copies: `../run/prepare.mjs <job> <work root> <job id>-<unit>` for each unit,
   and one more, `<job id>-accepted`, which is the accepted copy (its `work/` folder is where units land).
3. Units side by side: `../run/run-session.mjs <label> <unit copy>/work <that unit's prompt file>` for each, started
   together, each its own terminal; each ends with `UNIT DONE <id>`. Also run `../run/snap.mjs` if you want snapshots.
4. Land each when it ends, one at a time, in the order they end: `land.mjs <job> <accepted>/work <unit copy>/work <unit id>
   '<tests that reach it, run in the container>'`. The test command must fail (non-zero) when a test fails. UNDONE: the
   unit is taken back; STOPPED: a conflict, the accepted copy is as before. A unit not landed is listed; do not mend it by hand.
5. The whole check: `../run/judge.mjs <job> <accepted>/work`. FINISHED ends the run. Time it with the clock.
6. A mending session only if the check fails: a plain session (`run-session.mjs`) on the accepted copy with the failing
   tests named in its request; then the judge again.

## The clock

The sum of the spans a program would run back to back, not your own waits: the head's wall time, the slowest unit's wall
time, the last landing's span, the whole check, the mending session. Read from the run records (`sessions.jsonl` lines
from `run-session.mjs`, and `landing/<unit>/start.txt` and `end.txt` from `land.mjs`):
`node clock.mjs --head <head sessions.jsonl> --unit <unit 1 sessions.jsonl> --unit ... --land <landing/u1> --land ... --check <seconds>`.
`sessions.jsonl` is beside each run folder and holds its lines; pass the file of each session separately (a unit's own).

Not checked by the author: these tools were ported from the by-hand run on a Windows PC (a prompt maker and a landing
script) and have not been run against Docker or a model. The landing finds the unit's start by the commit message
"tests given" that `prepare.mjs` writes; give `--from` if a session rewrote history.

DONE
