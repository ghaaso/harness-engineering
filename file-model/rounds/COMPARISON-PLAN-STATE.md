# Comparison plan for the three rented cards (state, 2 Dec 2026)

Hand-over from the session that carried on the data-contract work. It stopped at its window line before writing the
plan. The owner's words are in `research-tree/build/DATA-CONTRACT-STATE.md` (all sections of his words); they outrank
this file and the brief `research-tree/build/briefs/COMPARISON-PLAN.md`.

## Done

- DATA-EXECUTION.md: the two stage-table cells fixed ("Player 2 builds against it", "Player 2 runs it on their own PC");
  DATA-EXECUTION.html rebuilt with the scratchpad converter. Neither DATA-EXECUTION nor DATA-CONTRACT (md or html) says
  "owner" or "partner" (grep, 0 hits). Both pages sent to him. Nothing committed.
- Usage read 2 Dec: week all models 47 %, Fable 44 %, resets 7 Dec 12:00 UTC.
- **His cap for the comparison plan: yes, 12 M tokens** (his answer to the "cap:" question, 2 Dec 2026: "Yes, 12 M cap").
  Not yet recorded in the journal (`node tools/journal.mjs`, dry run then --append): do that first.
- This session's own spend is not counted; count it from its transcript (per message.id) before going on. A rough guess
  is 4 to 6 M of the 12 M.

## The machine, from RunPod's own pages (read in the browser pane, 2 Dec 2026; generic URLs only)

- runpod.io/pricing ("Updated November 26, 2026"), Pods, Secure Cloud row **"RTX Pro 6000": 96 GB VRAM, 188 GB RAM,
  16 vCPUs, $2.69/hr**. Billed per second; no spot or preemptible pods. Other rows for scale: H100 PCIe 80 GB / 188 GB /
  16; B200 180 GB / 283 GB / 28.
- Storage: container disk $0.10/GB/mo; volume disk $0.10/GB/mo running, $0.20 idle; network storage $0.07/GB/mo under
  1 TB, high-performance $0.14.
- docs.runpod.io/pods/choose-a-pod (modified 23 Oct 2026): container disk is lost on stop; volume disk survives a stop,
  not a delete; network volume survives both. Community Cloud takes no new hosts.
- **Not yet confirmed:** that RAM and vCPUs are per card, so a three-card pod has 3 x 188 = 564 GB and 48 vCPUs. Read
  RunPod's "GPU types" reference (linked from that docs page) or the deploy page's per-GPU note; the machine's own
  figures are read at the first connection he allows (r58-0113). NVIDIA's page (facts/teacher-cards.md): 96 GB GDDR7
  ECC, 1,792 GB/s. Card speed against the 12 GB card: unmeasured (the pipeline design assumes 2.5x).

## Read in full by this session (the next must read the two learning files itself again: the gate checks its transcript)

The four learning files; the method rules' standard (lines 65-121); the hypothesis gate's form (code lines 1-139);
MODEL-HYPOTHESIS-2026-11-26 sections 0-1 and 3-9 (M1-M12, the ledger skipped); PIPELINE-DETAIL-2026-12-01 in full;
GRAPH-TRANSFORMER-HYBRID in full; ONE-MODEL-HYPOTHESIS answer, O6-O8; DATA-CONTRACT v0.3; facts/teacher-cards.md;
WHERE-IT-STANDS; improve/results/RESULTS-SO-FAR.md; card-run RUNBOOK.md and VERSIONS.md; r58-0113.

## Traps for writing the hypothesis file

- The gate's path rule matches only files directly in `docs/program/hypotheses/`; the brief's path
  `one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md` is not gated on write, so run `node tools/check-hypothesis.mjs
  <file>` on it before showing him.
- Blocks `### M1.` (or D1.) with seven labels, each `**Label.**` at a line start, in order: Depends on, Alternatives,
  Ruled out, Choice, Why, Rests on, Refuted if. A `## ` heading holding "graph of decisions" before the first block, one
  holding "Consistency across the decisions" after the last. Rests on: `N x.y`, `D x.y`, `record: <path that exists>`,
  `assumption`, or `count first: <what>`.
- **Any "N <digit>" or "D <digit>" anywhere is checked as a learning entry**: never write the co-change task as "D 4"
  or text search as "D 2" with a space; write D4, D2 or words.
- First 40 lines: `Not reached by a graph of thoughts: <what was done instead>` (he did not ask for one here).

## What the record gives the plan (facts to build on, not yet decisions)

- Candidates, each in its strongest recorded form: (1) the 1 Dec pipeline: retriever CodeRankEmbed 137 M (runner-up
  gte-modernbert-base 149 M; Qwen3-Embedding-0.6B if both leave the shortlist short), LightGBM lambdarank merge on
  processors, reader gte-reranker-modernbert-base 150 M (runner-up Qwen3-Reranker-0.6B), calibration; its P11 hour
  plan (20 min speed check, 1.8 h retriever, 1.5 h re-encode and merge, 3.5 h reader, 0.5 h calibrate) and "no teacher:
  does not fit 24 card-hours" (reopened by "no compromise"; teacher candidates Qwen3-Reranker-8B Apache, CodeRankLLM
  7.6 B MIT, both 15-16 GB bf16). (2) The graph family: model B of 26 Nov (linear first stage, three layers of typed
  gated sums rooted at the question, width at most 256, joint reading of the top 16) and the 30 Nov hybrid (model B
  plus attention among shortlist tokens with a relational bias). The hybrid holds model B as its arm "no attention
  between candidates", so training the hybrid whole plus that arm covers both. Its card slot was withdrawn on one
  processor test on old data; he ruled that drops are not truth. (3) Model A of 26 Nov (trees plus tuned reader) is the
  pipeline's merge stage's ancestor and the bridge arm's reference. (4) The floor on processors: counting with the
  one-over-size weight, recently changed, same folder, import neighbours, word search, named files, trace files, frozen
  similarity.
- Measured rates on the 12 GB card: encoder training about 28,000 tokens/s (137 M); 0.6 B with LoRA about 5,700;
  reading untuned at fp16: 150 M about 108,000 tokens/s, 0.6 B about 34,600.
- Memory is not what binds a 150 M model on a 96 GB card; compute is. Spare memory buys larger batches (more in-batch
  negatives for the retriever) and room for the big forms (big first, shrink after: his rule of 25 Nov).
- The processors and RAM beside the cards carry the exact columns, channels, merge fits, baselines and data loading,
  so no card waits on them.
- Before renting (so no paid hour is lost): Player 1's corpus and pilot counts; every exact column, index and negative
  precomputed and leak-tested on stored rows; each job smoke-tested on the PC's card at small scale in the same image;
  checkpoints every 30 min to the volume disk; a watchdog; a hard end per slot; a fixed order for dropping arms; upload
  sizes known.
- More hours: only for a job whose validation score is still rising beyond its interval at its last checkpoints
  (WHERE-IT-STANDS, "What follows" 4); a flat job gets none.

## 2 Dec 2026, the second session (2ddd46fb): done, and what is left

Done:
- His 12 M cap recorded: journal **r58-0062**.
- Spend, counted from transcripts per message id (input, cache creation, cache read, output): the first session
  (a2639dd8) 5.63 M in all, **4.61 M after his cap answer** (counted to this plan); this session about **4.5 M**
  (3.37 M counted at its 25th call, the rest estimated from its last contexts). About **9.1 M of 12 M used, about
  2.9 M left.**
- **Per card or per pod: not confirmed on RunPod's pages.** Read 2 Dec in the browser pane: the pricing page (one RTX
  Pro 6000 row: 96 GB, 188 GB RAM, 16 vCPUs; no rule for several cards), docs "GPU types" (memory only), docs "Choose a
  Pod" (nothing on vCPU), docs "Pod pricing" (nothing), docs API v2 "Create a pod" (an example pod's gpu block carries
  vcpuCount 16 and memory 64 for one 4090; no rule). The plan fits 188 GB and 16 processors and uses more if the first
  connection shows more.
- The four learning files read in full with Read; records read: PIPELINE-DETAIL in full, the hybrid in full,
  WHERE-IT-STANDS, teacher-cards, the model hypothesis M9-M12 and sections 5-8, ONE-MODEL O6-O8, the data contract
  sections 9-15, the 25 Nov RUNBOOK head. (The gate reads each session's own transcript: a session that writes a gated
  file must read MECHANISMS-NEURAL and MECHANISMS-DATA itself.)
- **The plan is written:** `docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md`, blocks
  `### M1.` to `### M8.`. Card 1 the pipeline whole (retriever 0:20-3:20, the evaluation repositories' spans encoded
  again 3:20-4:20, the 150 M reader 4:20-7:30); card 2 the graph family whole (its 150 M reader on the linear stage's
  top 16, 0:20-7:30, with the hybrid and model B 0:20-2:30 and the hybrid's arms on a quarter of the data 2:30-6:30
  beside it on the same card); card 3 the 0.6 B reader on card 1's shortlists and examples, 0:20-7:30; speed check
  0:00-0:20 and the full validation reading 7:30-8:00 on every card. **Its form is NOT checked yet**: the window
  ceiling refused `node tools/check-hypothesis.mjs` (this session was at 298 K against its 268 K line).

Left, for a fresh session (about 2.9 M of the cap):
1. Run `node tools/check-hypothesis.mjs docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md`
   and fix what it lists (the traps above apply). Do not redesign: the plan is written; only form faults are fixed.
2. His page, picture first: the three cards as lanes over the eight hours (the slots above, one word or two per box);
   a band below for the processors and memory (feed the cards all 8 h; merge refit 3:20-4:20; validation measures
   every 30 min; calibration 7:30-8:00); a marker at 7:30 for the more-hours rule. Then short panels: before renting
   (M5's eight steps in plain words), the more-hours rule (M8), what is not known yet (card speed, RAM per card or per
   pod, the data's size). Plain words, few numbers, no file paths or record ids, light, readable at about 1870 px. Check
   `.claude/hooks/design-skills.json` (the design gate) and load the artifact-design skill (or the Artifact quickstart)
   before writing it. Publish it as a private Artifact, look at a real screenshot, show it to him.
3. Report to him, short and plain. Nothing committed; nothing installed, downloaded, rented or run.

## 2 Dec 2026, the third session (4635d611): done

- Form check: `node tools/check-hypothesis.mjs docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md`
  printed "ok" on its first run (no faults). The plan was not changed, so this session did not read the two learning
  files (the brief makes that reading a condition of changing the plan).
- Design skills by the table: ux-designer and web-design-guidelines SKILL.md read; ui-ux-pro-max looked up in
  data/charts.csv; impeccable is his own call and was not run.
- His page: source `docs/program/hypotheses/one-model/COMPARISON-PLAN-2026-12-02.html`, published as a private Artifact
  https://claude.ai/artifact/F94gVog1jYggm5MoPugLUK. Looked at in a headless Edge screenshot at 1870 px, light: nothing
  clipped, no edits needed. Picture: three card lanes 0:00-8:00, processors and memory lanes (count and size drawn as
  not known), the PC column before 0:00, the 7:30 check, the dashed 8:00-10:00 extension; boxes show their detail on
  hover, focus or click. Panels: before renting (M5's eight steps), more hours (M8 and its queue), not known yet; a
  line of what needs his word.
- Spend: 1.41 M counted from this session's transcript to the publish (per message id: input, cache creation, cache
  read, output); about 1.8 M with the closing turns (estimate). About 1.1 M of the 12 M cap left.
- Nothing committed; nothing installed, downloaded, rented or run.

Points found in the plan while drawing it (listed, not changed):
1. Card 3's last half hour. "Shortfalls" says reading full shortlists with the 0.6 B reader takes hours (why the test
   is scored on the PC), yet M3 puts card 3's full validation reading, on the untuned and the tuned shortlists, into
   7:30-8:00. Whether it fits depends on the validation group's size: count it when the data size is known.
2. Merge refit timing (M4). The refit at 3:20-4:20 needs the tuned retriever's channel, whose vectors card 1 writes in
   that same hour, and only for "the evaluation repositories". The plan does not say whether the merge's fitting group
   is among them; if it is, the refit ends a little after 4:20 (still hours before 7:30).
3. The bar for more hours is worded two ways: "The answer in short" says the score "rose ... by more than its
   interval"; M8 says "the interval's lower end is above zero". M8 is the rule; the short answer should say the same.
4. M7 reads "the top 64 of the frozen shortlist" at each checkpoint for every reader, while the graph family's reader
   trains on the top 16; the plan does not say which the graph reader reads at validation.

## 2 Dec 2026, later: the owner rejects the plan's card use

- His words, verbatim, are in the brief of the session **gpu-utilisation** (`local_fd6c9a52-3e0a-4953-bf7f-7494aedff5bd`,
  Opus, kind analyse), started for them: one main job per card (the 0.6 B reader alone on a 96 GB card) leaves most of
  each card unused; a session is to learn GPU training use from teaching material, become expert, then redesign the
  card use. It writes `docs/program/learning/MECHANISMS-GPU-TRAINING.md`, revises the plan's card decisions (M2 to M4,
  M6 if the speed check changes) and builds his page. His standing approval to start sessions without asking was given
  the same day: "By the way, if we need to start another session, okay, just start it. Don't ask me for that. Consider
  my approval given before you asking." **Neither ruling is in the journal yet**: the append was refused by the window
  ceiling. Record both with `node tools/journal.mjs` (dry run, then `--append`), and save the standing approval as a
  feedback memory.
- **comparison-plan-2 (`local_85135d4f-9513-41e6-9c01-2ca95272eb28`) was NOT told**: the message was refused by the
  window ceiling. Whoever reads this first tells it: no page for the old card plan; form faults go into this file, not
  into the plan file, so that two sessions do not write one file.
- Tokens: the 12 M cap is used up and slightly overrun, about 12.3 M (the first session 4.61 M after his cap answer;
  the second about 7.7 M, most of it past its window line at about 0.3 M a call). The "about 2.9 M left" above is void.
