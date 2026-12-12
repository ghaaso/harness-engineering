# First-page build: the gate changes, applied (helper, build-invariant, Opus, 2026-12-01)

**The answer: the unit gate and the floor gate now hold the first-page build.** GATES-PATCH.md is applied exactly as written.
All four test commands pass, and the 18 rows are in `research-tree/build/rust-plan/`. Authority: the owner's "Yes, apply it"
(fp1-0014). Nothing is committed.

## What changed
- **Backups** of each changed file are kept beside this file as `*.before`: `migration-gate.mjs`, `migration-gate.test.mjs`,
  `unit-gate.mjs`, `unit-gate.test.mjs`, `floor-gate.mjs`, `floor-gate.test.mjs` and `ENFORCEMENT-TABLE.md`.
- **`.claude/hooks/migration-gate.mjs`**, M-a. The owner pattern now takes any journal id (`[a-z][a-z0-9]{0,7}-\d{4}`).
  `ownerRecord` is unchanged: an id still counts only if the journal has it with status owner, in a day folder dated
  2026-11-24 or later. So the gate is no weaker than before.
- **`.claude/hooks/unit-gate.mjs`**, U-a to U-g:
  - every session on a `Session` line of FIRST-PAGE-BUILD-STATE.md is held, with its helpers, against the fp- rows only;
  - for those sessions, an old Rust unit is refused as "not a unit of the first-page build";
  - the one-helper-a-unit rule counts the helper folders of all the named sessions;
  - the Rust top is held as before.
- **`.claude/hooks/floor-gate.mjs`**, F-a to F-g:
  - the session on the last `Session` line is held against the fp- rows, and its Hold lines are read from
    FIRST-PAGE-BUILD-STATE.md;
  - unit-gate starts logged by any named session count;
  - rows marked `on_finding` (F9) are never demanded;
  - the Rust top never sees fp- rows.
- **Tests appended** exactly as in the patch: 7 migration cases, 5 unit cases and 5 floor cases.
- **Rows:** the 18 files from `units/first-page/rows/` were copied into `research-tree/build/rust-plan/` right after F-d.
  All 18 are byte-identical to the staged copies. No existing row was overwritten.
- **`research-tree/build/ENFORCEMENT-TABLE.md`:** the first-page row now says what is in force, and the UG/FG legend line
  says it is in force.

## Test counts (after applying; no fix round was needed)
| command | before | after |
|---|---|---|
| `node .claude/hooks/unit-gate.test.mjs` | 15/15 | **20 pass, 0 fail** |
| `node .claude/hooks/floor-gate.test.mjs` | 22/22 | **27 pass, 0 fail** |
| `node .claude/hooks/migration-gate.test.mjs` | 106/0 | **113 passed, 0 failed** |
| `node .claude/hooks/selftest.mjs` | 245/0 | **245 passed, 0 failed** |

## The planted confirmations (run on the real hooks, rows and state files)
1. **Floor gate, a Stop for f0b21490** (the last `Session` line of FIRST-PAGE-BUILD-STATE.md): **refused**. Its message:
   `floor (RUST-RUN.md section 4, U5): 3 units ready with a free slot: fp-F0, fp-F1a, fp-L (helpers running 0 of 20).
   Start them, or write "Hold <unit or all>: <reason with a number>" in FIRST-PAGE-BUILD-STATE.md. Block 1 of 8 in a row.`
2. **Unit gate, a start of `build: Rust fp-F3` on opus from f0b21490:** **refused** (exit 2):
   `unit gate (U1): the builder of fp-F3 is started as build on opus; its row says build on sonnet
   (research-tree/build/rust-plan/fp-F3.json).`
3. **The Rust top (b680340f):**
   - **Floor gate: its Stop passes** (no output, "no unit ready"). That is the same decision as its real stops logged at
     22:02 and before, so the fp- rows do not touch it.
   - **Unit gate: the same planted fp-F3 start from b680340f is refused, by the old row check** (same message as in 2).
     That is "held exactly as before", which is what the patch promises (U-a). It is not "passes untouched". Before the
     rows were copied, this start was refused too, with a different message: no row for fp-F3. So the Rust top is not
     blocked from anything it could do before. But the patch filters fp- rows only for the first-page sessions, so the
     Rust top's unit gate reads them. I left this alone because it is outside the patch, and listed it below.
- **Clean-up after the plants:** both count files (f0b21490, b680340f) were put back byte for byte (each was `n:0`). The
  four lines the plants added to `.claude/logs/unit-gate.jsonl` and `.claude/logs/floor-gate/log.jsonl` (two denials, one
  block, one allow) were removed. Nothing else in the logs changed. Script and raw output:
  `C:\Users\User\AppData\Local\Temp\claude\29140a92c6ee6732\f0b21490-3144-44af-9c65-1961abe882ba\scratchpad\planted.mjs` and
  `planted-out.json` in the same folder.
- **What this means for the coordinator f0b21490:** its next real Stop will be blocked until fp-F0, fp-F1a and fp-L are
  started, or until a `Hold` line for them is written in FIRST-PAGE-BUILD-STATE.md. The gate blocks at most 8 times in a row.
  Its real Stop at 22:52 was let through with "no rows", because the rows were not in place yet.

## Still not enforced (GATES-WIRED.md's list, copied; one item added at the end)
- A wrong row: the gates trust the row files.
- F3 and F4 landing only after F1b. That is a landing order, not a start need; the coordinator keeps it.
- An F9 row starting only on a breaking finding of F7 or F8. It has no needs, by the coordinator's change; one round
  holds because there is one row a unit.
- Cargo jobs and the reused target folders. These are brief text. U3 allows tool writes in `target-<unit>`, not the
  reused folder, but cargo writes through the shell, which U3 does not see.
- At most three cargo builders at once. This follows from the needs: F2, F3 and F4 are the only three that can overlap.
  No WIDTHS.md line was added, because that file is outside the brief.
- A second helper in another named session within its first 16.7 s, before its meta file shows.
- A builder whose prompt hides its paths. Writes through the shell or by scripts.
- ~~From now until the patch is applied: everything above except the migration gate's step check.~~ No longer applies:
  the patch is applied.
- Added here: **the Rust top's unit gate reads the fp- rows** (U-e filters only for the first-page sessions). So b680340f
  could start an fp- unit with the row's kind, model and prompt lines once its needs have landed. Its floor gate never
  demands one.

Done: the patch is applied, the tests pass 20/27/113/245, f0b21490 is held by both gates, and b680340f's stop is untouched.
