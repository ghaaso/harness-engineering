# The file-finding pipeline in detail (state)

Session 948d4481 (Fable; the designer). Started 2026-11-30 from the session that wrote `ONE-MODEL-STATE.md`, to
produce the complete pipeline and a drawing of it. The owner's words for the task are quoted in that session's brief
and in `ONE-MODEL-STATE.md`; on 2026-11-30 he added, to this session: "go faster spawn subagents".

Deliverable: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md

Cap 5 M tokens for this session with its helpers (the brief: expected about 3 M, stop and tell him past 5 M).

Meter at the reading before the helpers: 5 % all models, 5 % Fable, reset 2026-12-07 12:00 UTC. Window 213 K of 1 M.

| helper | job | limit (expected), basis |
|---|---|---|
| A (Sonnet, collect) | model-card facts of the retriever candidates | 0.5 M (0.25 M), r57-0115: five Sonnet readers 767 K together |
| B (Sonnet, collect) | model-card facts of the reader candidates | 0.5 M (0.25 M), r57-0115 |
| C (Sonnet, collect) | model-card facts of the teacher candidates; the two cards' memory | 0.5 M (0.25 M), r57-0115 |
| D (Sonnet, collect) | licences and versions of the libraries | 0.5 M (0.25 M), r57-0115 |
| E (Sonnet, collect) | the coding agent's hook and tool interface from its documentation; the text of two calibration sources | 0.5 M (0.25 M), r57-0115 |

The helpers collect facts into a fixed table; the design is this session's own (CLAUDE.md rule 9). Nothing is
installed, trained or run.

## End of the task (2026-11-30)

- Done: the record `docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md` (P1 to P12); the owner's page
  https://claude.ai/artifact/PSse1wDBZezAw9HwHx7Xa7 (version 2; built by `docs/program/hypotheses/one-model/page/build-page.mjs`,
  looked at as a full-page screenshot at 1870 px with headless Edge); five facts files under
  `docs/program/hypotheses/one-model/facts/`; a section in `ONE-MODEL-STATE.md`.
- Spend, by `research-tree/build/tools/count-session.mjs` at the end: session 8.2 M over 28 calls (about 293 K a
  call, most of it the window read again), five helpers 3.1 M, total 11.3 M. That is past the brief's line of 5 M;
  the helpers themselves reported 52 K to 76 K each. Said to the owner in the closing message.
- Fetched from outside: model cards, library and documentation pages (text), and two papers as PDF into the session's
  scratchpad (arXiv 2107.07511, 2208.02814). Nothing installed.
- Open: the five counts at the end of the record (none run; the first four use data already held); nothing committed.

## The four counts (2026-11-30, after the owner's "Run the counts")

His go named no figure. The cap is computed (r57-0038: measured expected need plus a buffer) and was said to him in
the first line of the reply: expected about 8 M for the counts, stop at 12 M, on top of the 11.3 M already counted.

Cap 24 M tokens for this session with its helpers as the gate counts it (11.3 M before the counts + 12 M for them).

Meter at the reading before the helpers: 6 % all models, 6 % Fable, reset 2026-12-07 12:00 UTC. Window 400 K of 1 M.

Rules fixed before the run: `docs/program/hypotheses/one-model/counts/RULES-2026-12-01.md`.

| helper | job | limit (expected), basis |
|---|---|---|
| K1 (Sonnet, build) | count 1: clean anchors | 2.5 M (1.4 M), r58-0102: 45 K a message, about 30 messages |
| K2 (Sonnet, build) | counts 4 and 2: the untrained shortlist; similar past changes | 4 M (2.3 M), r58-0102: about 50 messages |
| K3 (Sonnet, build) | count 3: the agent's own cost of finding a file, from transcripts | 3 M (1.8 M), r58-0102: about 40 messages |

End of the counts (2026-11-30): all four done, each reproduction matched; results in
`docs/program/hypotheses/one-model/counts/` (COUNT1 to COUNT4), in the record's section "After the four counts", on
the page (version 3) and in journal r58-0301. Spend by `count-session.mjs`: total 21.3 M (session 14.6 M over 43
calls, eight helpers 6.7 M), so the counts took 10.0 M of their 12 M; the three count helpers reported 45 K, 95 K and
68 K themselves. Open: count 5 (reader seconds for both candidate readers; an inference run with a download of about
1.8 GB, needs his word). Nothing committed.

## Count 5: the readers' speed on the card (2026-11-30, after the owner's "Measure it")

His go named no figure; computed as before and said to him first: expected about 4 M, stop at 6 M, on top of the
21.5 M counted so far.

Cap 28 M tokens for this session with its helpers as the gate counts it.

Meter at the reading before the helper: 7 % all models, 7 % Fable, reset 2026-12-07 12:00 UTC. Window 453 K of 1 M.
Docker Desktop was not running; this session started it (engine up in 5 s, images intact). The card was free
(1.4 GB of 12 GB used, no compute job).

Rule fixed before the run: `docs/program/hypotheses/one-model/counts/RULES-2026-12-01.md`, "Count 5".
Run folder: `C:/research-runs/2026-12-01-reader-speed/`.

| helper | job | limit (expected), basis |
|---|---|---|
| K5 (Sonnet, run) | download the two rerankers, compare sizes and hashes, time them in the GPU container with the network off | 3 M (1.6 M), r58-0102: 45 K a message, about 35 messages |

End of count 5 (2026-12-01): done. The 150 M reader reads 107,943 tokens a second, the 0.6 B 34,628 (ratio 3.12); by
the fixed rule the 150 M one is now the reader. Files `docs/program/hypotheses/one-model/counts/COUNT5.md`,
`count5.json`, `count5.py`; the record's section "After the speed measurement"; the page (version 4); journal
r58-0302. Spend by `count-session.mjs`: total 28.3 M (session 19.7 M over 54 calls, nine helpers 8.6 M): this step
took 7.0 M against its 6 M stop, 0.3 M past the cap line above; said to the owner. Left on the machine: the run
folder with both models (1.8 GB) and the download's part files; Docker Desktop running (its own containers came up
with it). Nothing committed.
