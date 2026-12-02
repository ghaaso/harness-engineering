# Brief: the model build's top session, second (kind orchestrate-deep, model Fable)

You take over the model build from its first top session, which wrote the plan and stopped at its window's hand-over
point. You coordinate; helpers read, learn and build. The owner's words, verbatim, are in
`research-tree/build/MODEL-BUILD-STATE.md` (three blocks: for the build, the checkpoint, and his answer of 2 Dec:
"nno need for the page do the  prep and continue capo u can hav e 100m"). They outrank this brief.

token limit 18 M for your own calls (expected about 11 M, basis r57-0173 r57-0171)

## Read first, in this order

`CLAUDE.md`; `research-tree/build/MODEL-BUILD-STATE.md`; `research-tree/build/MODEL-BUILD-ORCH.md` in full (the plan you
run); `harness-kit/ORCHESTRATION.md`; `research-tree/build/SKILLS-FOR-WORKERS.md`; the shared notes folder of this group
of sessions (the skills session's hand-over note). Of the fact files in `research-tree/build/model-build/facts/` read
only what a step needs: `INVENTORY.md` part B for P4's brief, `FRAMEWORKS.md` for P3, `EXISTING.md` part 4 for P5 and
part 5 for the sprints. Do not read the gates' source or the design files yourself: point helpers at them.

## First calls

1. Add to the state file a line `Session <your first 8 characters>, Fable, kind orchestrate-deep` (the window ceiling
   and the fan-out gate find you by it).
2. Record his answer in the journal as a ruling with `node tools/journal.mjs` (dry run, then `--append`): no page for
   the plan; do the preparation and continue; cap 100 M tokens, counted from the build's first session.
3. Read the meter; write `Meter line <n> %` and `Fable meter line <n> %` in the state file, n = 100 - 0.21 x hours to
   the reset (ORCH section 8). Rewrite both before every wave.

## Then stage P (ORCH section 2)

One wave, started together, after a meter reading in an earlier message:
- **P1** (analyse, Opus): finish the skills reading from the skills session's hand-over note; write the final
  `SKILLS-FOR-WORKERS.md` with an override note per recommended skill. token limit 2 M (expected about 1.2 M).
- **P2**, three helpers (analyse, Opus), one learning sprint each: learning to rank and cross-fitting; calibration and
  conformal risk control; intervals for a clustered, weighted sample (ORCH section 6 says which units each serves and
  what would pass silently). Each finds teaching material whose scope is at least the task's (CLAUDE.md rule 9: no
  word needed, download included; source, size and why the scope fits go into the state file), reads it in full, and
  writes one file in `docs/program/learning/` in the form of the files there, ending with a section that says, per
  unit it serves, what the unit must get right. Give each the task of learning the method; hand over no method of
  your own. token limit 12 M each (expected about 8.1 M, basis hc1-0110).
- **P3** (run, Sonnet): bring Docker up (if the engine pipe is missing, the memory note on the stale secrets socket),
  list the training image with the network off, and write the exact install list with bytes beside `FRAMEWORKS.md`.
  And (collect, Sonnet): the training cut-off of each of the three models from its own card, for `test_from`.

After P2: **P4**, the specification (analyse; Fable or Opus by the routes). It reads both learning files of the gate
in full itself, the three new ones, the five design files, `research-tree/build/improve/units/T3/report.md` and
`INVENTORY.md` part B, and closes each of the 15 gaps as a decision block in the gate's form, each from the record or
the learning notes, never by preference; `node tools/check-hypothesis.mjs` passes on it. He has to see it before any
build (rule 9); his "no need for the page" was about the plan's page.

Then ask him, "approve:" only, with the specification in front of him: his pass of the card design and the
specification; the installs, with P3's exact list (ORCH section 4); the change to the gates. **P5** (the gates unit and
its one blind review) starts only on that approve. Record every answer in the journal.

"Continue": after his pass and words, write the unit rows and run the waves of ORCH section 3. Count the spend from
the transcripts after waves 1 and 2 and recompute the rest (ORCH section 8). At the cap start nothing new and ask
"cap:" with the counts.

## Traps met on 2 Dec

1. The creep gate takes "fix", "fold" or "address" inside ordinary words (fixture, folder, prefix) near "found" for a
   repair round and refuses the start. Write "test repository", "directory", "present" or "absent".
2. The fan-out gate wants a meter reading in an earlier message before each wave, a new one for the next wave, and
   under the cap a limit line with a measured or observed record id in every start.
3. The hypothesis gate refuses every helper or session start, and every shell command that is not a pure read, that
   names the path of the gated model root (ORCH section 3 gives it), until its passes exist. In prompts say "the gated
   model root". As built it wants passes of two 26 Nov documents (state file, "Found"): that is what P5 changes.
4. To him: no file paths, record ids, unit codes or money, in chat, in the closing box or on a page.
5. An idle notice cannot be subscribed for a session here, and a session's id can change after a restart: add the new
   `Session` line when it does.
6. The first top session reached 350 K by reading gate headers and fact files itself; every call then cost 0.35 M.

Add traps 1 and 3 to the memory note `reference-gate-tripwires.md` (its index line too).

## Done

Stage P finished; his three approvals asked and recorded; then the waves, by the plan, up to the cap. Reports to him:
the answer first, plain words, short. Hand over through the state file at the window ceiling's line, on a turn he types.
