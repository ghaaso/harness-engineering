# The file-finding pipeline in detail (2026-12-01)

Standing: a design record for the owner to see before anything is built, trained or run. Written 2026-11-30 by
session 948d4481 (Fable, the designer). It extends `ONE-MODEL-HYPOTHESIS-2026-11-30.md` (decisions O1 to O8) to the
owner's target of 2026-11-30: the exact set, nothing extra, files that do not look related still found, no agent
tokens spent. His words are in `research-tree/build/ONE-MODEL-STATE.md` (section "The owner's target") and in this
session's brief; they outrank this file. Nothing was installed, trained or run for it.

Not reached by a graph of thoughts: one designer, one reading of the record, the notes and the learning files; each
decision weighed once against them. No thoughts were scored or combined as records.

The owner's page: https://claude.ai/artifact/PSse1wDBZezAw9HwHx7Xa7 (source `page/build-page.mjs`, output
`page/pipeline.html`). State: `research-tree/build/PIPELINE-DETAIL-STATE.md`.

## The answer in short

1. **Index, before any question.** tree-sitter cuts every file into spans (one per definition, plus one skeleton span
   per file). Six stores are built from the spans and from `git log`: a span table, a BM25 word index (SQLite FTS5),
   span vectors (CodeRankEmbed, 137 M), change facts (commit × file rows), link edges, and vectors of past commit
   messages. A commit or an unsaved edit refreshes only what changed.
2. **Per question.** A parser makes one record {kind, text, named, time}. Six channels propose spans and files (exact
   names, words, meaning, joint changes, links, similar past changes). A LightGBM ranker merges them on
   repository-relative features. The shortlist is cut by the reader's token budget, not at 50.
3. **The reader** (gte-reranker-modernbert-base, 150 M, fine-tuned; chosen over Qwen3-Reranker-0.6B by the speed
   measured on 2026-12-01, see "After the speed measurement") reads each shortlisted span beside the question with a facts line,
   twice: after pass 1 the spans above the cut become anchors, their change partners and linked files are pulled in,
   every candidate's facts are rewritten relative to the anchors, and pass 2 reads what is new or changed.
4. **Needed or not.** The logit becomes a probability by temperature scaling fitted on repositories no model trained
   on. A span's body is sent if p ≥ t / (t + C): t its size in tokens, C the tokens the agent spends finding it alone.
   A threshold shift per repository is set by conformal risk control and follows that repository's outcomes.
5. **The agent** (a Claude Code session) does not search first. Hooks send its prompt, its diff after each edit and
   its failing output; the pack lands in its context. A tool `locate()` is its re-query when the set was wrong. A stop
   hook names unchanged change partners once. Delivered against changed is logged per task.
6. **Training**, once, on the three rented cards: the retriever (InfoNCE, hard negatives from the same repository),
   then shortlists and the merge, then the reader (binary cross-entropy per span), then calibration. No large teacher:
   it does not fit 24 card-hours.

## Shortfalls and limits, said first

- **Nothing is measured.** Every time and size is arithmetic on three rates our own record measured on the 12 GB card
  (below, "Rates"), or is marked estimate. The rented card's speed is an assumption (2.5 × the 12 GB card).
- **C is not measured.** The cost rule's one constant, the tokens an agent spends finding a needed file by itself, sets
  every threshold. The page's example uses C = 2,000 as a placeholder.
- **The second pass has one null against it in a cheaper form.** Columns read from the trees' own top 10 gave no gain
  on the change question (`record: docs/program/hypotheses/hybrid-counts/PRF-SCORING-2026-11-30.md`). P6 says why the
  reader form differs and what count decides it before any training.
- **The shortlist is the ceiling.** On our three repositories the old ranker's top 50 held 52 to 85 % of right files
  on the change question and its top 200 held 79 to 99 % (`COUNTS-2026-11-30.md`, old data, tuning split). A span
  the first stage does not put in front of the reader is never delivered, except through the closure step.
- **Labels are the edit set.** A file the agent must read but not change is in no label. A file the fix adds cannot be
  an answer. The outcome log (P9) is the only source for the first; the second is reported as a miss.
- **Two sources were read in part, from a helper's line pointers**: the conformal prediction tutorial (sections 4.6 and
  5.1) and the conformal risk control paper (sections 1.1, 2.1, 3.2). The rest of both was not read. Temperature
  scaling is not in either; it is marked `assumption`.
- **Channel P (similar past changes) rests on no source read here.** It is marked `assumption` with its reasoning and a
  count that removes it.
- **Link edges are resolved by name**, so a call edge is approximate; no type checker or build is used.
- **The serving process runs in a container** on the owner's PC, because Python is not installed on the host.

## What was verified, and where

Five Sonnet helpers collected facts into fixed tables, reading raw model cards, config files and the hub's API (not
fetch summaries), each with the public id only in its requests. The design choices are this session's.

| facts file | what it holds |
|---|---|
| `facts/retriever-cards.md` | eight embedding models: parameters, licence, context, dimension, pooling, prefix |
| `facts/reader-cards.md` | seven rerankers: form, pointwise or listwise, template, readout, licence |
| `facts/teacher-cards.md` | seven large models; the memory of the RTX PRO 6000 (96 GB) and the RTX 5070 (12 GB) from the maker's pages |
| `facts/library-facts.md` | licence, version and Windows wheel of eighteen libraries |
| `facts/agent-interface.md` | Claude Code hooks and MCP limits, quoted from the documentation; pointers into the two calibration sources |

**Rates measured on the 12 GB card in our own record** (`record: research-tree/build/improve/CANDIDATES.md`;
`record: research-tree/build/improve/EXPAND-2026-11-25.md`; `record: research-tree/build/improve/units/REPAIR/report.md`):
SweRankEmbed-Small (the CodeRankEmbed architecture) embedded 28,341 chunks in 337 s: 84 a second at 512 tokens, fp16.
Qwen3-Embedding-0.6B (the reader's backbone size) embedded 68,102 chunks in 1,076 s: 63 a second, about 32,000 tokens a
second. SweRankEmbed-Small trained at 0.37 s a step of 8 questions with 3 negatives at 256 tokens: about 28,000 tokens a
second. Qwen3-0.6B with LoRA and gradient checkpointing trained at about 1.8 s for the same step: about 5,700 tokens a
second.

## Named choices

Sizes, licences and context lengths are from the cards (the facts files); memory is parameters × 2 bytes, computed.

| role | choice | size | licence | context | memory at use | runner-up, and what measurement picks |
|---|---|---|---|---|---|---|
| retriever (channels S, P) | `nomic-ai/CodeRankEmbed` | 136.7 M, 768-d, CLS | MIT | 8,192 | 0.27 GB | `Alibaba-NLP/gte-modernbert-base` (149 M, Apache-2.0, 8,192, no remote code): the one with more right files in the shortlist on held-out repositories after the same fine-tuning. `Qwen/Qwen3-Embedding-0.6B` (596 M, Apache-2.0, 32 K, 1,024-d) only if both leave the shortlist short |
| reader | `Qwen/Qwen3-Reranker-0.6B` | 596 M | Apache-2.0 | 32 K (card) | 1.19 GB | `Alibaba-NLP/gte-reranker-modernbert-base` (150 M, Apache-2.0, 8,192; encoder with a classification head): the one with the higher exact-set rate at equal seconds per question |
| teacher | none in the first run | | | | | `Qwen/Qwen3-Reranker-8B` (8.19 B, Apache-2.0, same template and yes/no readout) or `nomic-ai/CodeRankLLM` (7.61 B, MIT, listwise); used only if the reader's errors are relevant-but-unlabelled files (P11) |
| merge | LightGBM 4.7.0, objective `lambdarank` | a few MB | MIT | | processor | a linear model, as the check that trees add anything |
| parser | tree-sitter (Python binding 0.27.0) with tree-sitter-language-pack 1.28.0 | | MIT | | processor | a precise indexer per language (SCIP): needs each project to build, so not for unseen repositories |
| word index | SQLite FTS5 (BM25 built in) | | public domain | | processor | Tantivy 0.27.0 (MIT) if a 400-word question takes over 50 ms on the largest repository |
| vector search | exact dot product in PyTorch 2.15.0 | | BSD-style | | 154 MB per 100,000 spans (768 × 2 bytes) | faiss-cpu 1.16.0 flat index (MIT): same result, only past a few million spans; no GPU wheel for Windows |
| serving | one Python process, PyTorch + Transformers 5.24.1, fp16 | | Apache-2.0 | | about 3 GB of 12 GB (estimate) | onnxruntime-gpu 1.32.0 if the measured time is over budget; text-embeddings-inference states no Windows support |
| agent interface | Claude Code hooks + one MCP tool (`mcp` 2.3.0, MIT) | | | | | |

Ruled out by licence (cc-by-nc-4.0): SweRankEmbed-Small and -Large, SweRankLLM-Small and -Large,
jina-code-embeddings-0.5b, jina-reranker-v3. SweRankEmbed-Small is CodeRankEmbed fine-tuned (its card and the API), so
starting from CodeRankEmbed keeps the architecture our record already tuned and loses only the published weights.

## Every component: reads, writes, cost at use, the problem it answers

Times are estimates unless marked measured. "Agent tokens" are tokens of the coding agent's own model.

| component | named tool | reads | writes | time on the PC | agent tokens | answers |
|---|---|---|---|---|---|---|
| index build | tree-sitter, SQLite FTS5, CodeRankEmbed | files, git history | the six stores | once; 13 min per 68,000 spans (from the measured 84/s) | 0 | an unseen repository: nothing in the index is learned from it |
| refresh | post-commit git hook; `git status` before each question | changed files | rows and vectors of changed spans | under 1 s | 0 | the index is never behind the code being edited |
| question parser | regular expressions, name table | prompt, error output or diff | {kind, text, named[], time} | under 10 ms | 0 | one entry for three kinds of question |
| E exact names | SQLite lookup | named[], span table | spans, flag, trace depth | under 5 ms | 0 | questions that name the place |
| L words | FTS5 BM25, top 200 spans | question words | spans, scores | 10 to 50 ms | 0 | identifiers and error strings no model trained on |
| S meaning | CodeRankEmbed, dot product, top 200 | question vector | spans, cosines | about 20 ms | 0 | question and code in different words |
| H joint changes | SQL over change facts | named and top files | weight per partner | 10 to 30 ms | 0 | files that change together with no textual tie |
| G links | SQL over link edges | named and top files | neighbours, kind, direction | under 5 ms | 0 | the cause one call or import from the symptom |
| P similar past changes | CodeRankEmbed, dot product | question vector | votes per file from 20 nearest commits | under 5 ms | 0 | history for a question that names no file |
| merge | LightGBM lambdarank | relative features per channel | one order over candidates | under 10 ms | 0 | scores that mean the same in any repository |
| reader, pass 1 | Qwen3-Reranker-0.6B fp16 | question + span + facts, about 700 tokens | a logit per span | about 2 s for 64,000 tokens | 0 | whether this code answers this question |
| anchors and closure | set operations, SQL | spans above the cut, change facts, links | new candidates, facts relative to anchors | under 50 ms | 0 | a file needed because another is |
| reader, pass 2 | same model | new and changed inputs | logits | about 0.5 s for 16,000 tokens | 0 | files unrelated in text |
| needed or not | temperature scaling, cost rule, conformal shift | logits, span sizes, outcome log | body, pointer or nothing | under 1 ms | 0 | the exact set |
| pack | string assembly | kept spans | text, at most 10,000 characters by hook | under 5 ms | the pack only | the needed lines, not whole files |
| outcome log | transcript reader, git | delivered, read, changed | a row per task; the threshold shift | after the task | 0 | the cut follows this repository |

## The graph of decisions

P1 (the unit) fixes what every store and model handles. P2 (stores) and P3 (the question record) feed P4 (channels).
P5 (merge and shortlist) sets what the reader can see. P6 (the reader and how candidates see each other) feeds P7
(needed or not), which feeds P8 (what is delivered). P9 (the agent's side) uses P8 and feeds P7 through the outcome
log. P10 (which models) follows from P4, P6 and the cards. P11 (training) serves P4 to P7 under the rented hours. P12
(tests) checks all of them. O1 to O8 of the earlier design stand unless a block says "changed".

### P1. The unit that is indexed, read and delivered

**Depends on.** The owner's target (parts of files, nothing extra); O2 (a file scores as its best chunk).

**Alternatives.** (a) the whole file; (b) fixed chunks of 512 tokens; (c) one span per definition (function, method,
class header) from a syntax tree, plus one skeleton span per file (path, imports, signatures), and line windows for
files with no definitions.

**Ruled out.** (a): whole files gave longer contexts and fewer right elements than skeletons (notes/agentless-localisation.md,
5.2.1), and the reader's input is capped. (b): a chunk boundary cuts a function, so a delivered range is not a unit the
agent can use, and labels (the hunks of a fix) do not align with chunks.

**Choice.** (c). Every model and store works on spans; a file's score is its best span; the delivered item is a span's
line range.

**Why.** Pinpointing is then not a separate stage: the thing ranked is the thing delivered (SweRank ranks functions and
takes the file as the best function: notes/swerank.md). The skeleton span gives files a way to be needed as a whole (a
new function goes here) and is the compressed view of a file the reader can afford (notes/agentless-localisation.md).
tree-sitter parses without a build and tolerates broken syntax (`facts/library-facts.md`), which an unseen repository
and a half-edited file both need.

**Rests on.** record: docs/program/hypotheses/one-model/notes/swerank.md; record:
docs/program/hypotheses/one-model/notes/agentless-localisation.md; record:
docs/program/hypotheses/one-model/facts/library-facts.md; D 4.4 (the irreducible fact is the unit).

**Refuted if.** On held-out repositories the share of a fix's changed lines that fall inside the delivered ranges is
lower with spans than with 512-token chunks at equal delivered tokens.

### P2. The stores and their refresh

**Depends on.** P1; O3 (history as exact counts); demand R4 (only what was known at the moment of the question).

**Alternatives.** For history: (a) a table of pair counts; (b) the single facts, commit × file with time and size,
counts computed per question. For words: bm25s, Tantivy, SQLite FTS5. For vectors: an approximate index, or one matrix
searched exactly. For refresh: rebuild, or update only what changed.

**Ruled out.** (a): pairs are a projection that cannot be undone and cannot answer "as of time t" (D 4.3; the record's
fault D-a). An approximate vector index: a repository holds tens of thousands of spans, an exact product is a few
milliseconds. bm25s: its README states no incremental add or delete (`facts/library-facts.md`).

**Choice.** One SQLite file per repository: `files`, `spans` (id, file, symbol, lines, tokens, content hash), `symbols`,
`refs`, `edges` (typed, directed), `commits`, `touches` (commit, file, added, removed), and an FTS5 table over path
words, symbol name and body with identifiers split. Two float16 matrices on disk: span vectors and commit-message
vectors. Refresh: a post-commit git hook re-parses changed files and re-encodes spans whose hash changed; before each
question `git status` finds unsaved edits and they are indexed first.

**Why.** The stored fact is the irreducible one (D 4.4): a change touched a file at a time; every count is a view
computed for the question's moment (D 9.1, D 9.4), so nothing leaks from later. FTS5 has BM25 built in and lives in the
same file as the span table, so words and spans change in one transaction. The dirty check is needed because the
change question is asked about code that is not committed, and a hook does not fire when a shell command rewrites a
file (`facts/agent-interface.md`, b).

**Rests on.** D 4.3; D 4.4; D 9.1; D 9.4; record: docs/program/learning/COMPARISON-WITH-OUR-WORK-2026-11-25.md (D-a);
record: docs/program/hypotheses/one-model/facts/library-facts.md; record:
docs/program/hypotheses/one-model/facts/agent-interface.md.

**Refuted if.** A 400-word question over the largest repository's spans takes over 50 ms in FTS5 (then Tantivy); or
co-change counts for ten anchor files take over 100 ms from the facts (then a cache keyed by commit, never a stored
pair table).

### P3. The question record

**Depends on.** O1 (one record for three kinds).

**Alternatives.** The agent states the kind; or the parser detects it; names found by a model, or by lookup in the
repository's own name table.

**Ruled out.** A model for names: the exact channel carries most of the file-level signal when a name is present and a
vector blurs it (notes/locagent.md, table 6); a lookup is exact and free.

**Choice.** Kind from the caller where it knows (the hook that sent a diff or an error) and by pattern otherwise
(diff headers; stack-trace forms per language). `named` = every path-like token that matches the files table, every
identifier that matches the symbols table, every trace frame resolved to the span holding that line; frames of outside
libraries dropped, their names kept as text. The record carries the time, and the list of spans already delivered.

**Why.** O1. The delivered list makes later answers differences, so the agent never pays twice for a span.

**Rests on.** record: docs/program/hypotheses/one-model/notes/locagent.md; record:
docs/program/hypotheses/one-model/notes/agentless-localisation.md (half of issues name the file).

**Refuted if.** The kind detector is wrong on more than a few percent of real prompts (then the kind token is dropped
and the reader sees the text alone).

### P4. The channels

**Depends on.** P2, P3; O2, O3, O4.

**Alternatives.** The five channels of O2; adding (P) similar past changes: the 20 earlier commits whose message is
nearest to the question vote for the files they touched, weighted by similarity, by one over the commit's size and by
age; a learned sparse retriever in place of L.

**Ruled out.** Learned sparse retrieval: no account of transfer to a new vocabulary (O2). Raw counts as channel
scores: a tree model cannot go beyond the range it saw (D 8.1).

**Choice.** E, L, S, H, G as in O2, on spans, plus P. H and G start from the named files and from the top five files
of E, L and S fused by rank. H's weight is the record's best counting form: the sum over joint commits of one over the
commit's other files, decayed by age.

**Why.** O2 and O3 for the five. P: history as O3 has it needs a starting file; an issue that names none has no
history channel at all. A commit message is a short text of a need with the files that answered it: the same relation
as the task, stored in the repository itself, needing no training on that repository (demand R3). It also reaches
files with no words in common with the question, which the owner's target requires. No source read here tests it:
`assumption`.

**Rests on.** D 2.9; D 3.2 (the one-over-size weight); D 8.1; N 9.5 (counts are sums, computed outside the models);
record: docs/program/hypotheses/search-model/FACTS-MODELS-SO-FAR.md; assumption (channel P); count first: the share of
right files channel P adds to the shortlist on the three repositories we hold, on questions that name no right file.

**Refuted if.** P adds under 2 % of right files to the shortlist on held-out repositories (drop it); or S adds none
over the others on questions that name no right file (O2's rule).

### P5. The merge and the size of the shortlist

**Depends on.** P4; O2 (relative features); the reader's speed (P6).

**Alternatives.** A fixed top 50 files (O2); a fixed top 200; a shortlist cut by the reader's token budget; a small
fast reader in front of the reader.

**Ruled out.** A fixed 50: on our repositories it held 52 to 85 % of right files on the change question, and a missed
file is never delivered (changed from O2). A fixed 200 through a 0.6 B reader: about 140,000 tokens, over 4 s. A third
model: one more trained part for what the budget rule and the closure step give.

**Choice.** LightGBM `lambdarank` over, per channel, the file's rank, its share of the repository's best score and its
z-score, plus the kind. The shortlist is the files in merge order, each with its two best spans, until the reader's
budget is full: 64,000 tokens for pass 1 (about 2 s at the measured-rate estimate), about 64 files and 90 spans.

**Why.** The first stage decides what the reader can ever see (notes/tonellotto, T 3.1), so its size is set by the one
real limit, reader seconds, and is computed, not chosen. What the shortlist misses is reported as the pipeline's
ceiling, and the closure step (P6) is the second way in.

**Rests on.** record: docs/program/hypotheses/hybrid-counts/COUNTS-2026-11-30.md (part b); record:
docs/program/hypotheses/one-model/notes/cross-project-bug-localisation.md (scores keep the scale they were learned
on); D 8.1; count first: the share of right files inside the budgeted shortlist per repository, with the new channels.

**Refuted if.** The budgeted shortlist holds under 85 % of right files on held-out repositories (O2's line): then the
150 M encoder-reader, if it reads more spans in the same time (between 1.3 and 4 times, unmeasured: see "After the
four counts"), takes the reader's place (P10).

### P6. The reader, and how candidates see each other

**Depends on.** P1, P5; O5 (a pointwise cross-encoder from a pretrained reranker, facts as text).

**Alternatives.** (a) pointwise, facts relative to the named files only (O5); (b) a listwise reader with all
candidates in one context; (c) two pointwise passes: the spans pass 1 puts above the cut become anchors, their change
partners and linked files join the candidates, every candidate's facts are rewritten relative to the anchors, pass 2
reads what is new or changed; (d) a set network over the candidates' reader vectors with counts and links in the
attention.

**Ruled out.** (a) alone: whether a file is needed often depends on which other files are, not on the question (the
second and third file of a fix: notes/swerank.md, point 3); a pointwise score with facts tied only to named files
cannot carry that, and an issue may name none. (b): the one 0.6 B listwise model found is non-commercial and needs
remote code (`facts/reader-cards.md`), and candidates in one causal context see only those before them, an order
effect SweRank shuffles against. (d): a new part trained from scratch, and its cheap form gave no gain (r58-0300).

**Choice.** (c), fixed at two passes. Input per span: instruction with the kind; question, 384 tokens at most; then
`path | symbol | lines`, the facts line, and the code, 512 tokens at most. Facts: named or not, trace frame, joint
changes with each anchor as a count of that file's changes and the age of the last, link kind and direction to each
anchor, votes from similar past changes, the span's ranks in L and S. Output: logit(yes) − logit(no).

**Why.** What candidates need to know of each other is which are already judged needed and how each stands to those:
counts, link kinds, directions. A sum keeps a multiset and attention does not (N 9.5), so the pipeline computes those
exactly and writes them as text; describing a candidate relative to the asked-about thing is the remedy for a score
that cannot depend on the pair (N 9.10; N 12.7). The closure step is the cheap form of an agent's second turn
(notes/swerank-plus.md). Two passes keep the cost known (notes/agentless-localisation.md). Against the null: the trees'
anchors were their top 10, of which about one or two in ten were right; here anchors are spans above a calibrated cut,
and the reader weighs a tie together with the candidate's content, which the null's four columns could not. The
counts give the room: 27 to 38 % of all right files lie outside the top 10 and are tied to a right file inside it.

**Rests on.** N 9.5; N 9.8; N 9.10; N 12.7; record: docs/program/hypotheses/hybrid-counts/COUNTS-2026-11-30.md;
record: docs/program/hypotheses/hybrid-counts/PRF-SCORING-2026-11-30.md; record:
docs/program/hypotheses/one-model/notes/swerank-plus.md; count first: on data held, among files tied to a right
file in the top 10 only (clean anchors), the share that is right, against the 1.9 to 2.6 % found for ties to any
top-10 file.

**Refuted if.** That count shows no more enrichment with clean anchors than with all top-10 files (then pass 2 is
dropped before any training); or, after training, the delivered set with pass 2 is no better than without it on
held-out repositories; or the reader's score for right files does not fall when the facts line is removed (O3's rule).

### P7. Needed or not

**Depends on.** P6; the owner's target; the outcome log (P9).

**Alternatives.** (a) a fixed top k; (b) one probability threshold; (c) a threshold per span from two token costs;
(d) a threshold set to bound the miss rate (conformal risk control); (c) and (d) together.

**Ruled out.** (a): the owner's words. (b): it ignores that a wrong 3,000-token class costs fifty times a wrong
60-token helper. A raw model score read as a probability: "uncalibrated confidence scores give false safety"
(record: docs/program/learning/MECHANISMS-REASONING.md, 5.4).

**Choice.** p = sigmoid((z − b − λ) / T), with T and b per kind fitted on calibration repositories. Body sent if
p ≥ t / (t + C); a pointer (path, symbol, lines, signature; s tokens) if p ≥ s / (C − r) and the body rule fails; else
nothing. t is the body's tokens, r the cost of one exact read. C is measured from agent transcripts without the
pipeline: the tokens of search and read calls up to the first touch of a needed file, plus the share of tasks where it
is never found times the cost of a failed task. λ is the smallest shift for which
n/(n+1) · R(λ) + 1/(n+1) ≤ α on the calibration questions, R being the mean share of needed spans missed; α is the miss
share the cost rule gives on the calibration repositories. As a repository's own tasks finish, they join the
calibration set with a higher weight and λ is chosen again.

**Why.** Sending costs t whatever happens; not sending a needed span costs C + t; so sending wins when t < p (C + t).
Both costs are in tokens and both can be measured, which is what makes the cut a computed parameter. The miss share
is a loss that does not increase as the set grows and is bounded by 1, the conditions of the risk-control theorem,
whose multilabel example is this case (a set of classes per input, the share missed). The guarantee is an average over
exchangeable questions; a new repository breaks that, so recent data from the same repository gets more weight, the
tutorial's form for a drifting distribution. That form is stated for coverage, not for risk: carried over as an
assumption. Only the miss side is controlled; the wasted tokens are reported.

**Rests on.** record: docs/program/learning/MECHANISMS-REASONING.md (5.4); record:
docs/program/hypotheses/one-model/facts/agent-interface.md (the pointers into arXiv 2208.02814 sections 1.1, 2.1, 3.2
and arXiv 2107.07511 sections 4.6, 5.1, read by this session); D 2.7 and D 1.2 (the repository is the unit of the
calibration sample); D 5.3; assumption (temperature scaling; weighting for risk control); count first: C, from the
agent transcripts we hold.

**Refuted if.** On test repositories the measured miss share is more than twice α after the first twenty tasks of a
repository (the shift does not track); or the agent's whole-task tokens with the cost rule are no lower than with a
plain top 5.

### P8. What is delivered

**Depends on.** P1, P7; the hook limits.

**Alternatives.** Paths only (O5's ten paths); paths with line ranges; the code itself.

**Ruled out.** Paths only: the agent then reads whole files, most of which it did not need.

**Choice.** A text pack: one line per span (path, lines, symbol, level, p, the strongest fact as its reason), bodies
inline in order of value until 10,000 characters, the rest as pointers; adjacent ranges joined; one last line naming
the most likely span not sent. Spans longer than the reader's 512 tokens are scored in windows and sent as the windows
that pass, under the signature.

**Why.** A hook's injected context is capped at 10,000 characters with no setting to raise it, and text over the cap is
replaced by a file path the agent is not told to read (`facts/agent-interface.md`, f). The reason on each line lets the
agent discard a doubtful span without opening it.

**Rests on.** record: docs/program/hypotheses/one-model/facts/agent-interface.md.

**Refuted if.** Agents given pointers open them in under a tenth of cases where the span was needed (then pointers are
noise and the pointer rule is removed).

### P9. The agent's side

**Depends on.** P3, P8; the documented interface of the coding agent.

**Alternatives.** (a) a tool the agent must decide to call; (b) hooks that call for it; (c) both.

**Ruled out.** (a) alone: the agent spends a turn deciding and may search first, the cost to be saved.

**Choice.** (c). A prompt hook (`UserPromptSubmit`, default limit 30 s) sends the prompt and injects the pack before
the first model turn. A hook after `Edit` and `Write` sends the working-tree diff as a change question; a hook after a
shell command whose output holds a trace or a failing test sends it as an error question; each returns only spans not
yet delivered. An MCP tool `locate(text, have, not_needed, found)` is the agent's own re-query: `not_needed` spans are
excluded for the session, `found` files become anchors and the closure runs from them. The agent's search tools stay;
each use after a delivery is logged as a miss. A stop hook names, once, any change partner above the body threshold of
an edited file that was left untouched. At the end, delivered against read and changed (from the transcript and the
commit) is one row in the outcome log.

**Why.** Hooks add context without a model turn (`facts/agent-interface.md`, a to c), so the first answer costs the
agent no tokens beyond the pack. Conditioning the next query on what the last one found is what helped in the
multi-turn work, and more queries without it did not (notes/swerank-plus.md): the re-query carries what the agent
learned. The stop check is the change question asked at the moment its answer is cheapest to act on.

**Rests on.** record: docs/program/hypotheses/one-model/facts/agent-interface.md; record:
docs/program/hypotheses/one-model/notes/swerank-plus.md.

**Refuted if.** With the hooks on, the agent's own search calls per task do not fall against the same tasks without
them.

### P10. Which models

**Depends on.** P4, P6; O7; the cards.

**Alternatives.** The table under "Named choices".

**Ruled out.** By licence: every cc-by-nc-4.0 model. A 0.6 B or 7 B retriever first: each pass over the training corpus
costs more (measured 1.3 × for the 0.6 B; a 7 B about 13 ×) and the plan needs three passes.

**Choice.** CodeRankEmbed for S and P; Qwen3-Reranker-0.6B for the reader; both fine-tuned in full.

**Why.** CodeRankEmbed is the architecture our record already tuned and timed, started from a text-retrieval encoder
and trained on code pairs (notes/cornstack.md), MIT. The reader must start from a pretrained reranker (O5), take an
instruction so the kind has a place, and read 1,000 tokens; Qwen3-Reranker-0.6B does, under Apache-2.0, and its 8 B
sibling has the same template and readout if a teacher is ever used. The two close pairs are decided by the
measurements in the table.

**Rests on.** record: docs/program/hypotheses/one-model/facts/retriever-cards.md; record:
docs/program/hypotheses/one-model/facts/reader-cards.md; record:
docs/program/hypotheses/one-model/notes/cornstack.md; N 1.1.

**Refuted if.** As the table's last column says.

### P11. Training, in the rented hours

**Depends on.** P4 to P7; O6; the rates above; three cards for about eight hours.

**Alternatives.** For the reader's loss: a softmax over the shortlist (O6), or binary cross-entropy per span. For a
teacher: a 7 B or 8 B reranker's scores as soft targets, or none. For order: retriever first, or reader first.

**Ruled out.** The softmax (changed from O6): it gives an order inside one list; a set decision needs a probability per
span that means the same across questions. A large teacher in this run: scoring 45,000 questions × 16 spans × 700
tokens with an 8 B model at one thirteenth of the 0.6 B's rate is about 22 of the 24 card-hours; and the labels are
the fix itself, which an untuned teacher does not improve on.

**Choice.** Whole repositories in four groups: train, merge-fit, calibration, test. Before the rental, on the PC:
clone, parse, index, encode with the base encoder, mine negatives. Then: (1) 20 minutes: measure real speed, scale the
counts by rule. (2) Retriever, 1.8 h: InfoNCE, in-batch negatives plus 7 hard negatives per question from the same
repository at the same moment (top of BM25 and of the base encoder, and change partners), other right spans masked,
gradient caching; never a span of a file that changed with a right file soon after; 150,000 examples of about 4,500
tokens, 2 passes. (3) 1.5 h: encode again with the tuned encoder (3.4 M spans), run the six channels, fit the merge on
the merge-fit group. (4) Reader, 3.5 h: binary cross-entropy on the yes/no logit over its own shortlists, all right
spans and 12 sampled wrong ones, facts included; half the examples with anchor facts, anchors drawn from the truth
with one wrong anchor in ten; the facts line dropped in 15 %; about 45,000 questions × 16 spans × 700 tokens, one
pass. (5) 0.5 h: score the calibration and test groups; fit T, b, λ.

**Why.** The retriever goes first because the reader trains on the first stage's mistakes (O6). The budget follows
from the rates: per card 2.5 × 28,000 tokens a second for the encoder and 2.5 × 5,700 for the reader. Encoding again
is the step that bounds how many repositories get full shortlists. Anchors from the truth with noise teach the reader
to use anchor facts without trusting them blindly; at use anchors are predictions, and that gap is stated.

**Rests on.** record: research-tree/build/improve/units/REPAIR/report.md; record:
research-tree/build/improve/EXPAND-2026-11-25.md; record: docs/program/hypotheses/one-model/notes/cornstack.md;
record: docs/program/hypotheses/one-model/notes/swerank.md; N 13.6; D 3.3; D 2.9; D 6.1; D 6.4; assumption (2.5 × per
rented card; full fine-tuning of the 0.6 B at the LoRA rate).

**Refuted if.** The speed measured in the first 20 minutes is under half the assumed one (then the reader's examples
are halved by rule and that is said); or the reader trained with anchor facts is worse on pass 1 inputs than one
trained without.

### P12. How it is judged

**Depends on.** P1 to P11; O8.

**Alternatives.** Rank measures (hits in the top ten); set measures; the agent's own cost.

**Ruled out.** Rank measures as the result: the target is a set, and a top ten always delivers ten.

**Choice.** On test repositories, questions after every base model's cut-off, per repository and per kind: the share
of questions whose delivered set is exactly the needed set; the share of needed spans missed; tokens sent that were
not needed; the share of needed files the shortlist held; and the agent on the same tasks with and without the
pipeline: whole-task tokens, time, and whether the fix is right. The baseline is word search plus counting on the same
repository, with the share of repositories where the pipeline is worse.

**Why.** O8, with the measure changed to the thing the owner asked for.

**Rests on.** D 6.1; D 6.2; D 7.1; D 7.2; D 7.3; record:
docs/program/hypotheses/one-model/notes/cross-project-bug-localisation.md.

**Refuted if.** With the pipeline the agent's whole-task tokens are not lower, or its fixes are right less often, on
repositories it was not trained on.

## Consistency across the decisions

- P1 and P8 agree: the unit ranked is the unit delivered. P2 and P6 agree: counts are computed exactly from single
  facts and reach the reader as text; no model counts.
- P5 and P6 agree: the shortlist is cut by reader seconds, and the closure step is the second way in for what it
  misses. If P5's refutation holds, P10's runner-up reader replaces the reader, and P11's reader budget is unchanged.
- P7 depends on a number nothing here measures (C). Until it is, the cut rule is a formula, not a behaviour.
- P11 changes two points of the written design: binary cross-entropy for the softmax, and no teacher. P5 changes one:
  the shortlist is not 50.
- The one tension: P6 keeps a mechanism whose cheap form was null. Its count is the first thing to make, on data held,
  before any training.

## What is decided by the written design, what is new, what is an estimate

- **From O1 to O8:** one question record; exact names, words, meaning, joint changes and links as channels; a file
  scores as its best chunk; a learned merge on relative features; history as counts given to the reader as text; links
  as one hop; a cross-encoder of about 0.5 B from a pretrained reranker; whole repositories held out and tests after
  the cut-off.
- **New here:** the span as the unit with a skeleton span; the six stores and their refresh; channel P; the shortlist
  by token budget; two reader passes with anchors; binary cross-entropy; calibration, the cost rule and the conformal
  shift; body, pointer or nothing; the hooks, the re-query tool, the stop check and the outcome log; no teacher; base
  weights chosen by licence; the hour plan.
- **Estimates and candidates:** every time except the three measured rates; the rented card's speed; C; the shortlist's
  share of right files with the new channels; whether pass 2 helps; whether channel P helps; the number of error
  questions with a known fix; the two runner-up models.

## The counts to make first (no training; data already held needs no word, anything else does)

1. Clean-anchor enrichment (P6): among files tied to a right file in the top 10, the share that is right.
2. Channel P's added share of right files in the shortlist, on questions that name no right file (P4).
3. C: tokens spent finding a needed file, from our own agent transcripts (P7).
4. The budgeted shortlist's share of right files with channels E, L, H, G and P untrained (P5; O2's first count).
5. Reader seconds for 64,000 tokens on the 12 GB card with the untuned 0.6 B reranker (an inference run: needs his
   word).

## After the four counts (2026-11-30; the owner's "Run the counts")

Counts 1 to 4 were run by three Sonnet helpers against rules fixed before the run
(`counts/RULES-2026-12-01.md`): node scripts, processor only, the improvement round's tuning split only, held-out data
not opened; each first reproduced the figures of `COUNTS-2026-11-30.md` it builds on (all matched). Scripts, numbers
and result files: `counts/count1.mjs` to `count4.mjs`, `COUNT1.md` to `COUNT4.md`. Count 5 (reader seconds) was not
run: it is an inference run and needs his word. Standing of everything below: measured, three repositories, tuning
split, old data.

| count | result (FixFlow / clinic / zulip) | by the fixed rule | what it changes |
|---|---|---|---|
| 4. untrained shortlist (reciprocal rank fusion of the channels the round's tables hold) | right files in the fused top 64: change question 88.3 / 62.0 / 72.3 % (channels L, H, G); issue question 81.0 / 67.9 / 83.2 % (L, H; E empty, G not available). Top 200: 98.9 / 89.4 / 89.4 and 98.8 / 86.9 / 94.0 %. The trees at 64: change 89.4 / 55.9 / 62.6, issue 91.4 / 81.8 / 92.1 | under 85 % in five of six cells; under 70 % in two (clinic) | stage 1 is the bottleneck (O2's rule: work on stage 1 before any reader). The first stage is built and measured before the reader is trained; count 5 for both readers decides the shortlist's size. G as a channel did not add right files in clinic and zulip (62.9 and 74.6 % at 64 without it): it stays as a fact for the reader, its place as a channel left to the trained merge (O4's rule) |
| 2. channel P, word form (BM25 of the query against earlier commit messages, 20 commits vote) | top 64 without and with P: 81.0 → 91.4, 67.9 → 78.8, 83.2 → 85.4 % | P stays (2 points or more in at least two repositories) | P4 holds on this evidence. Limit: the old queries are commit messages, so message-to-message matching is easier than a real issue |
| 3. C, the agent's own cost of finding a file | 88 sessions, 169 tasks of the product and clinic folders. Prompt names no needed file (124 tasks): per needed file a median of 1,908 tokens of search input and output (25th 0, 75th 6,337, mean 10,205), 2.5 search calls, 4 model turns. First read of a needed file: median 1,060 tokens | no threshold; C = 1,900 (the median, as fixed) | the cut rule has its constant. The expected-cost form would use the mean, five times higher; that choice is open and said so. Not in C: tasks where the file is never found; reads of unedited files count as search although some were needed reading; tokens are characters / 4 |
| 1. clean anchors | files outside the top 10 tied to a right file inside it: 71 / 51 / 306 per task, 3.07 / 4.06 / 0.484 % right, against 1.92 / 2.58 / 0.238 % for ties to any top-10 file (ratio 1.60 / 1.57 / 2.04) | cannot tell (neither line met) | pass 2 is neither confirmed nor dropped. The strength of the tie separates: five or more joint changes are 23.0 / 26.4 / 1.45 % right (base rates 1.15 / 1.15 / 0.088 %), two to four 7.4 / 9.4 / 0.31 %. Predicted anchors (the trees' top 1, 44 to 58 % right) give ties as good as clean ones (3.5 / 3.5 / 0.55 %). So the closure pulls partners in order of tie strength inside its budget, as P6 has it; whether the reader picks the right one among them is untested |

Found on the way, not resolved: none of the 217 tuning issue queries names a right file, because the round's cleaning
strips the edited files' paths and names from the message; the raw messages name a right file in 140 of 217 (65 %),
not "about a third" as the earlier record says of commit messages. So channel E's value on real issue text is not
measured by any of this.

Corrected by the counts' reading of the record: this file and the page said the 150 M reader "reads about four times
the spans in the same time". That was the parameter ratio. Our own measured encoding rates for the two architectures
(84 against 63 inputs a second) give 1.3. The claim now reads "between 1.3 and 4 times, unmeasured", and count 5 is
the measurement that settles it.

## After the speed measurement (2026-12-01; the owner's "Measure it")

Count 5, by the rule fixed before the run (`counts/RULES-2026-12-01.md`, "Count 5"); files `counts/count5.py`,
`count5.json`, `COUNT5.md`; run folder `C:/research-runs/2026-12-01-reader-speed/`. Both models as published, untuned,
fp16, in the round's GPU container (`d2-embed-gpu:3`, torch 2.15.0, transformers 5.24.0) with the network off, on the
RTX 5070; weights' sizes and SHA-256 matched the hub's listing; nothing installed. Standing: measured, one card, one
run of three repeats, speed only.

| model | input | best batch | tokens a second | seconds for 64,000 tokens | peak memory |
|---|---|---|---|---|---|
| Qwen3-Reranker-0.6B | 700 tokens | 8 | 34,628 | 1.85 | 1.9 GB (7.2 GB at batch 64) |
| Qwen3-Reranker-0.6B | 350 tokens | 8 | 39,800 | 1.61 | 1.5 GB |
| gte-reranker-modernbert-base | 700 tokens | 8 | 107,943 | 0.59 | 0.4 GB |
| gte-reranker-modernbert-base | 350 tokens | 64 | 113,071 | 0.57 | 0.8 GB |

Both loaded together: weights 1.4 GB, peak 2.2 GB. Ratio at 700 tokens: 3.12 (2.89 with the 0.6 B's faster first
run). In 2 s: about 99 spans for the 0.6 B, about 308 for the 150 M.

**By the fixed rule (2.5 times or more): the 150 M reader, `Alibaba-NLP/gte-reranker-modernbert-base`, becomes the
first choice for the reader; `Qwen/Qwen3-Reranker-0.6B` becomes the runner-up.** This replaces the reader named in
"The answer in short", in "Named choices", and in P6, P10 and P11 above; the measurement that can reverse it is the
one P10 names (the exact-set rate at equal seconds, after the same fine-tuning). What follows from it:

- The shortlist (P5) is cut at the reader's 2 s: about 215,000 tokens, about 300 spans, about 200 files, where count
  4 found 87 to 99 % of right files untrained. Pass 2 gets 48,000 tokens (under 0.5 s).
- The reader's input (P6): the 150 M model has no instruction slot, so the kind is a tag at the start of the
  question; question 200 tokens at most, path and facts about 70, code 430, 700 in all, as timed. Its score is its
  classification logit.
- Training (P11): the reader is the size of the retriever, so its training speed is taken as the retriever's measured
  one (an estimate): about 200,000 questions × 16 spans in the same 3.5 h, in place of 45,000.
- Memory at use: about 2 GB of the 12 GB.
- The earlier estimate for the 0.6 B model (32,000 tokens a second, from its embedding sibling's measured rate) was
  within 8 % of the measured 34,628.

Not measured: reading quality of either model on our task; the two running at the same moment; a loaded card;
flash attention; real spans as inputs (only their lengths). Departures from the rule, as the run reported them: the
0.6 B's template takes 76 of its 700 tokens, so its code part was 424 tokens; its readout ran the head on the last
position only; the 150 M model's inputs were assembled by hand because its tokenizer class lacks one method.

## Sources

Read in full by this session: the hypothesis of 2026-11-30 and its eight notes; the four learning files; the facts of
the models so far; the counts and the second-pass result of 2026-11-30; the research-method rules. Read in part, from
line pointers: arXiv 2208.02814 (sections 1.1, 2.1, 3.2) and arXiv 2107.07511 (sections 4.6, 5.1). Collected by
helpers into `facts/`: the model cards, the library pages, the coding agent's documentation.
