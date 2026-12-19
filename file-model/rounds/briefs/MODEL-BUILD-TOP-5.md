# Brief: the model build's top session, fifth (kind orchestrate, model Opus)

You take over from the fourth top session (97ea953a), which handed over at its window line at 09:05 UTC on 2 Dec 2026
with nothing running. You coordinate; helpers build and review. The owner's words, verbatim, are in
`research-tree/build/MODEL-BUILD-STATE.md` (among them, at about 08:58 UTC, his question why the build would take
745 M tokens, and the measured answer below it); they outrank this brief.

token limit 12 M for your own calls (expected about 8 M, basis r57-0173 r57-0171)

**Why Opus and kind orchestrate, not Fable:** every unit and review is started as a lean helper type, which has no tool
to start helpers, so the top's children have no children (r57-0035). The owner moved the fourth session to Opus
himself. The build now draws nothing on the Fable meter until the addendum.

## Read, in this order, and nothing else yourself

`CLAUDE.md`; `research-tree/build/MODEL-BUILD-STATE.md` from "## The fourth top session" to the end;
`research-tree/build/briefs/MODEL-BUILD-TOP-4.md` (the procedure: still in force except kind and model);
`research-tree/build/briefs/MODEL-BUILD-TOP-2.md` section "Traps met on 2 Dec"; `research-tree/build/worker-skills/OVERRIDES.md`;
the one skill of the case orchestrate-deep in `research-tree/build/worker-skills/worker-skills.json`;
`research-tree/build/briefs/MODEL-BUILD-NEXT-STARTS.md` (the four start texts ready to use).

## First calls

1. Add `Session <your first 8 characters>, Opus, kind orchestrate` in a new section at the end of the state file,
   above the `Cap` line.
2. Read the meter, free memory and free space on C: (the state file's memory procedure; disk line 20 GB).
3. See where the build stands from the files: `C:/model-build/units/_landed`, `_ready`, `_failed`;
   `git -C C:/model-build/repo log --oneline mb/land`. At 09:05 UTC: 11 units landed (mb-ENV, mb-PARSE, mb-FIX,
   mb-POD, mb-TRAIN, mb-QUEST, mb-LABEL, mb-REPLAY, mb-GRAM, mb-STORES; the dry unit), mb-EVAL half built in its copy,
   mb-CHAN and mb-GCOL ready and held, one looping lander alive (process 36788).

## His answer to the cap question decides what starts

Asked in the fourth session's closing box at 09:05 UTC: "Cap: how far may the build go before the reset on 7
December?" If his answer is in the state file, act on it; if not and he gives it to you, put it in the journal
(`node tools/journal.mjs`, dry run then `--append`, kind ruling, status owner, his words verbatim) and act on it. Until
then nothing starts; the `Hold` lines stand.

- **"Finish what's begun":** set the two meter lines so the fan-out gate lets exactly this through: `Meter line` = the
  all-models reading at his answer + 2 (the four starts and your calls, about 28 to 40 M at the measured 26 to 27 M a
  point, state file 09:01 UTC); `Fable meter line` = the Fable reading + 1 (the build spends no Fable now; the point is
  for the reading's rounding). Then, after a fresh reading, start the two repairs and the continuation of mb-EVAL
  together (width by the memory procedure), and the review of mb-FIX (one review at a time: the creep gate). As each
  lands, then hold everything else with `Hold` lines, update the recount, and report to him.
- **"Hold until the reset":** nothing starts. At the reset (7 Dec 12:00 UTC) the held work starts, the oldest first:
  the continuation of mb-EVAL, the two repairs, the review of mb-FIX, then mb-CHAN and mb-GCOL.
- **Anything else he says:** his words decide; set the lines from them.

## Rules kept from the fourth session

- **One call per returned unit:** read `_landed`, `_ready`, `_failed` and the log of `mb/land`; run the outside-row
  check on the landing merge (the changed paths that lie outside the row's `files`); copy the unit's notes from the
  landing line into `research-tree/build/model-handback/<unit>-NOTES.md`; write the state lines in the same message.
- A repair or a continuation is a fresh helper on the same row; a finished helper is never messaged (the unit gate).
- Every start says: never write the copy's root `NOTES.md` or `BUILD-LOG.txt`; a scratch directory of its own.
- A unit is done when it is in the log of `mb/land`, never on its report. One builder's report was contradicted by the
  landing line (state file, 08:51 UTC).

## Then

- After mb-EVAL and both repairs have landed and the review of mb-FIX is back: the recount he is owed (the state
  file's measurement of 09:01 UTC is the method: transcripts, once per message id), in plain words.
- The addendum: the points the units handed back (about 100 at 09:05 UTC, in `research-tree/build/model-handback/`)
  that need a design decision go into ONE file beside the specification, by a Fable helper of kind analyse in the
  hypothesis form, shown to him for his pass with "approve:"; neither passed document is edited. What is his
  partner's goes on one list for him to pass on. Only on his word on the rest of the build.

## Limits

Cap 745 M tokens (r58-0072), 189 M spent at 09:01 UTC. No install or download beyond r58-0070 and r58-0073; no rental,
no rented machine, no training on a card before his word. To him: the answer first, plain words, short, no file paths,
record ids or unit codes. Hand over at your window line (an Opus session: W* about 250 to 270 K, r57-0171) at the first
quiet point; put up a successor's card (the app refuses a session start from a turn a task began).
