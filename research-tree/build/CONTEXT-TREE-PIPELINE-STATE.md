# The session tree, the pipeline step: state

Session f0150aac (the top session, Opus; transcript `f0150aac-275c-4ee9-9d44-da836844c871`)
Cap 15 M tokens for this step (the owner, 2026-12-02 09:52 UTC: "Yes, 15 M (Recommended)")

Brief, with his words in full: `research-tree/build/briefs/CONTEXT-TREE-PIPELINE-BRIEF-2026-12-02.md`.
Orchestration: `harness-kit/ORCHESTRATION.md` with `.claude/hooks/tier-routes.json`, as he ruled on 2026-12-02. This step has no orchestration document of its own.

## Plan, priced: the kind of job sets the model and the effort

| # | session | kind | model, effort | limit | expected | basis | starts |
|---|---|---|---|---|---|---|---|
| 1 | point-by-point reading | read | Sonnet, medium | 2 M | about 1 M | r58-0102 | first |
| 2 | architecture document | analyse | Opus, high | 9 M | about 6 M | hc1-0110; this work's Opus design sessions, 2.51-4.24 M counted | after 1, only if nothing blocks |
| 3 | picture | build | Sonnet, medium | 2 M | about 1 M | r57-0173 | after 2 |
| top | coordination | orchestrate | Opus (this session) | about 2 M | | a top session's message re-reads 200-280 K (r58-0102) | |

The limits plus coordination add up to 15 M, the cap.

Why these models and efforts:
- Routes: read goes to Sonnet, analyse to Opus, build to Sonnet (the tier routes).
- Efforts: Sonnet at medium for readers and ordinary code. Opus at high, because no record shows xhigh beat high (`harness-kit/ORCHESTRATION.md` section 8; r57-0421; r57-0207).
- No Fable: analyse goes to Fable only where one session must hold several fields in one window. Session 2 reads about 150 K tokens, which fits an Opus window.

## Sessions

| # | app id | transcript | spend counted | state |
|---|---|---|---|---|
| 1 | local_9c3d913a-70f4-4fc7-bed8-b9ac9f3af249 (tree-points) | `14ebeca7-ba11-4bc8-8035-fe67cade5bc1` | 1,282,219 (9 message ids, peak window 158,744) | done 09:56:10 UTC; nothing blocks |
| 2 | local_5c53645c-b8b0-44f9-a374-d5de083507e3 (tree-pipeline) | `297c43d1-a9b7-4487-a20a-bc20900db44d` | 6,293,906 (27 message ids, peak window 337,633) | done; held at its window line, copied by the top session |
| 3 | tree-picture (app id in the linked-sessions list) | | | started after 10:12 UTC on Sonnet, medium effort, after the meter read 77 % / 77 % in the message before |

## Log

- 2026-12-02 09:52 UTC, top session: the owner agreed the cap of 15 M. The meter read just before the question: 76 % all models, 77 % Fable, reset 2026-12-07 12:00 UTC. The top session's window was 138 K.
- 2026-12-02, top session: the owner's rulings were recorded as r58-0077 (follow the orchestration guide; smaller model and effort wherever the output is the same) and r58-0078 (the cap). Session 1 was started on Sonnet at medium effort with the limit line of the brief; the meter reading of 09:50 UTC was in an earlier message.
- 2026-12-02, session 1 finished: `docs/program/hypotheses/context-tree-pipeline/FIVE-POINTS-2026-12-02.md`, written between 09:52 and 09:56:10 UTC. All five points are answered and nothing blocks. Points for session 2 to settle: whether a lens counts as a witness where no check exists (write side); the catalog has an earning rule but no size (fixed start); the knowledge store is absent from the design, and its slot for a ranker is the join (lookup). Counted by `research-tree/build/units/context-tree-2/count.mjs`: 1,282,219 against the limit of 2 M. Top session's coordination since the cap is about 1.1 M by its calls, not yet counted.
- 2026-12-02, session 2, checkpoint at its window line (309 K against a line of 240 K; the hook then refused every call but this one, so no clock time could be read): the architecture document is written in full but the window-ceiling hook refused the write to its output path. Complete text: `research-tree/build/units/context-tree-pipeline/SESSION2-DRAFT.md`; everything after its first separator line is the document, unfinished nowhere. To finish (a short job, no reading needed): copy that text unchanged to `docs/program/hypotheses/CONTEXT-TREE-PIPELINE-2026-12-02.md`, then write its last line `DONE <UTC time>` from the clock. Nothing blocks. Settled in it: a lens is never a witness, it can only mark an entry against (J5); the catalog has no chosen size: it is the set of items the lookup cannot bring that earn their place, counted per item, changed only between jobs (section 7); the store joins the lookup at the question record, the candidates, the check, the untrained score and the gate before acting on a fix; the ranker at the candidates (code by vector) and the score of what is not binding, admitted per kind of question on unseen repositories by kit v2's own D102 bound; neither touches what binds (J9, J11). Eleven shortfalls of the store and their tuning (4.3, 4.4); eleven joins J1 to J11; sixteen cooperation points listed, not solved; the Picture section is ready for session 3.
- 2026-12-02 10:11:53 UTC, top session: copied the text after the draft's first separator line, unchanged, to `docs/program/hypotheses/CONTEXT-TREE-PIPELINE-2026-12-02.md` (66,009 characters, sections 0 to 11 and Picture). Then wrote its DONE line from the clock. This was a one-command job, done in the top session as the guide says. Session 2 counted 6,293,906 against its limit of 9 M. The meter read 77 % all models and 77 % Fable in the message before session 3 started. Spent before session 3: 1.28 M + 6.29 M + the top session's coordination (about 2.5 M by its calls, to be counted at the end), plus session 3's limit of 2 M: about 12 M against the cap of 15 M.
- 2026-12-02T10:15:33Z, session 3: DONE
- 2026-12-02 after 10:15 UTC, top session: session 3 (local_fcc5695e-b1d3-487b-929d-d0e08ea6641d, transcript `c453f9c5-bd0a-4c29-a223-0319bc90e816`) drew the picture: `docs/program/hypotheses/context-tree-pipeline/context-tree-pipeline.png` (1880 x 2285, with the drawio, the SVG and `build-diagram.mjs`). It shows five lanes, each a pipeline, with the sixteen open points at the foot. The top session looked at it at full size; the lines between lanes are dense in the middle, and nothing is cut. Counted from the transcripts, once per message id:
  - session 3: 1,494,592 (13 message ids, peak window 131,583) against its limit of 2 M;
  - the top session since his request (09:46:12 UTC): 3,902,702 over 24 messages at windows of 138 to 210 K, against an estimate of about 2 M;
  - the step: 1,282,219 + 6,293,906 + 1,494,592 + 3,902,702 = 12,973,419 against the cap of 15 M, before the top session's closing messages.

  The step is DONE. Nothing was built, run or committed. It waits on the owner's pass.
- 2026-12-02 10:20 UTC, top session: the owner passed the architecture ("Yes, it passes"). His pass opens the planning of the build; the build itself waits on a plan and a cap agreed with him.
