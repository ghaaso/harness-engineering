# rounds: the round in flight

The working papers of a build round that is running, whatever the part: its state file (a `.md` directly here that
names its session and its cap), `briefs/`, `units/<unit>/`, a `plan.json` if the round has a planned build. The hooks
read them here (`docs/ENFORCEMENT-TABLE.md`, the note at its top).

`WIDTHS.md` is the one file that stays: the widths every session of this repository is held to by the count gate.

When a round closes, its papers leave this folder for the part they belong to: the state file, plans and briefs to
`<part>/rounds/`, each unit's folder to `<part>/results/`. Between rounds this folder holds `WIDTHS.md` and nothing else.

Before 19 December 2026 this folder was `research-tree/build/`, and every round's papers stayed in it (8,151 files).
`node tools/moved.mjs <old path>` gives a path's place today.
