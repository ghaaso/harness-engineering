# P4: the trained model as an adviser (layer 3): which questions, which open model, how it enters the kit

Part designer P4, 1 December 2026, Opus. Sources and quoted passages: `P4.notes.md` beside this file.
Not reached by a graph of thoughts: one designer read the record, the four learning files, the F2 cards and the method
sections of the kept candidates' papers, and weighed each decision once against them; no thoughts scored as records.

**In short.** The owner's expectation holds in part. An open model built for exactly this use exists: SweRank's
retriever (issue text to the code a fix changes), 137 M parameters, itself CodeRankEmbed fine-tuned on issue-fix pairs.
Its weights are non-commercial, so the kit cannot ship them; its base, CodeRankEmbed, is MIT and the paper gives the
recipe. So the kit's model is the record's file-finding pipeline: open pre-trained models (CodeRankEmbed, MIT;
gte-reranker-modernbert-base, Apache-2.0) transferred once by that recipe across many public repositories, never trained
per repository, never built from scratch. No open model exists for errors or co-changes (F2's gaps); code facts and
counts answer those. The kit keeps every promise without the model; advice changes only speed.

## Hands to the others

**The query (one, for every use).** `advise(text, kind, named, tree) → {level, tree, model_id, list}`; `kind` in {item,
error, change}; `list` = files ranked, each `(path, p, spans, why)`: `p` a calibrated probability that the item's own
diff writes the file (M6), `spans` its best definitions, `why` the channel that put it there (named, words, meaning,
history, link). `level` in {A0 none; A1.0 untrained channels; A1.1 plus the retriever; A1.2 plus the reader}. Every
path comes from the index of that published tree, so an invented path is impossible by construction. Same input, same
output (fixed weights, ties broken by path); the answer is logged as an event and replayed, never recomputed.

**To P3.** Advice is the write set D47 uses for an item with no exact anchor (free text; a failure whose trace has no
repository frame). P4 needs from P3: the path and symbol table (channel E), the trace frames of a failure (exact),
import and call edges (channel G), `rw(diff)` at each landing (the outcome log, M7). Where an item names a path, a
symbol or a test, P3's exact answer comes first and advice only ranks around it.

**To P1.** `p` and `spans` for batching, order (longest first on P3's size over advised files) and the brief (P3's D48
start map built on the files that pass the cut of M6). **Interface point, argued in M6:** advice may move the opening
width only inside a ceiling computed without advice (the check's width, the windows, the workers, the list's count), so
E has an advice-free upper bound; the account's rules and constants (alpha, r_start, c_call, the cap) never read advice;
advice may raise W_est in the regime test only up to the same ceiling.

**To P2.** One input event `AdviceReady(job, item, generation, tree, level, list)`. Its only effects: an unclaimed item's
advice and batch, and the brief of a start not yet made. A named property for the checker: in every reachable state,
`AdviceReady` (any list, including a wrong one) leaves published trees, obligations, the balance and every attempt's
state unchanged. Advice that is not in by the moment the split would start without it is not waited for (M9).

## The graph of decisions

M1 (which questions) fixes what the adviser is for. M2 (one adviser, at levels) follows from M1 and the record. M3 (the
retriever) and M4 (reader and merge) fill M2's levels; M5 (tuning) serves M3 and M4. M6 (how advice enters) and M7 (how
a wrong answer is found) bind it to P1, P2 and P3. M8 (how it is shown) gates every level; M9 (cost) sets which level
runs on which machine.

### M1. Which questions the adviser answers, and which layer 2 answers exactly

**Depends on.** Merged list sections 6 and 7; P3's queries; P1's "To P4" line.
**Alternatives.** For each of five questions (task text to files; error to files; change to co-changing files; an
item's size; test order): (a) a trained model; (b) layer 2's exact answer; (c) a count over the repository's history;
(d) nothing.
**Ruled out.** A trained model for the change question: every learned model in the record ended near counting, and the
one published learned form (Java, per project) has the count as its strongest feature and decays after 60 days (notes,
co-change paper 4.3.3 and abstract). A trained model for errors: no open one exists, the record holds no error labels,
and the one fine-tune found learns one codebase's function names (notes, stack-trace paper III, V.B), an identity no
other repository shares. A size model: none exists and P1 charges real amounts, so a wrong size costs only order. A
model for test order: P3's reach is a fact and the full run decides anyway.
**Choice.** Task text to files: the model, the one question code cannot answer (from plain words to a place). Error:
P3 first (the trace's repository frames; the tests' reach), the same adviser with `kind = error` only where the trace
has no repository frame. Change: history counts (sum over joint commits of one over the commit's other files, decayed by
age) inside the same query, `kind = change`; at the commit point only P3's `rw` decides. Size: P3's lines over the
advised files, replaced by the job's measured items. Test order: P3's reach, then each test's recent failures (a count).
**Why.** A count must be a sum computed outside any network (a mean or attention cannot count), so history stays a
program; a model trained on one repository's identities says nothing about another. Where the item names its place,
the fact beats any guess. The model pays where it alone acts: a helper's start (210 s and 1.26 M tokens before its
first write) and items whose overlap is otherwise unknown.
**Rests on.** N 9.5; N 9.10; N 13.7; D 2.9; record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; record: research-tree/build/units/kit-design/P3-CODE-FACTS.md; record: docs/program/hypotheses/search-model/FACTS-MODELS-SO-FAR.md; record: research-tree/build/units/kit-design/P4.notes.md
**Refuted if.** On replayed jobs, items whose failure trace has a repository frame are better placed by the adviser than
by the frames; or a trained change model beats counts on held-out repositories by more than their run-to-run spread.

### M2. One adviser, shared with the file-finding pipeline, run at three levels

**Depends on.** M1.
**Alternatives.** (a) none (A0); (b) a kit-only model; (c) the record's pipeline (untrained channels, a tuned retriever,
a tuned reader, a merge on repository-relative features); (d) a generative file selector (SWE-Fixer-Retriever-7B); (e)
a search agent (LocAgent's 7B, CodeScout); (f) a network trained from scratch over the code graph or history.
**Ruled out.** (b): the kit's question is the pipeline's issue question with the item's text; a second model doubles
training and tests for no new input. (d): returns a file set, no score, and picks only among word search's top 30
files (its training kept only cases inside them, notes 5.2), so a file sharing no word with the item is out of reach.
(e): a loop of turns per item (234,197 prompt tokens per issue for LocAgent in SweRank's count, notes G.2); a list of a
few files, no scores; CodeScout states no licence. (f): one vector per file cannot depend on the pair asked about,
and every such model in the record plateaued near counting for that reason.
**Choice.** (c), at levels: A1.0 the untrained channels (exact names, words, history, links, similar past changes) fused
by rank, processor only; A1.1 adds the retriever (M3); A1.2 adds the reader (M4) where a card exists. Each level is
calibrated (M6) and enters only after M8 shows it pays.
**Why.** The record's count found the untrained union holding 62 to 88 % of right files in its top 64 and 87 to 99 % in
its top 200 on three repositories: a floor that needs no training and no card. A large coding model finds code without
tools; what tools add is mostly exposure (notes, small-agent study), so the adviser's worth to a Claude helper is fewer
search turns, which a ranked list gives without a loop.
**Rests on.** N 1.1; N 9.4; N 9.8; record: docs/program/learning/COMPARISON-WITH-OUR-WORK-2026-11-25.md; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; record: research-tree/build/units/kit-design/P4.notes.md
**Refuted if.** On held-out repositories A1.0 alone moves start tokens and clashes as much as A1.2 (the trained parts
then do not earn their card hours), or A0 matches A1.0 (the adviser does not pay at all).

### M3. The retriever: an open pre-trained code embedder, transferred by a published recipe

**Depends on.** M2.
**Alternatives.** CodeRankEmbed (137 M, MIT); SweRankEmbed-Small (137 M, non-commercial; CodeRankEmbed tuned on
issues); Qwen3-Embedding-0.6B (596 M, Apache-2.0, 1,024 dimensions); gte-modernbert-base (149 M, Apache-2.0); C2LLM-0.5B
(497 M, Apache-2.0); bge-code-v1 (1.54 B, Apache-2.0); 7 B embedders (nomic-embed-code, SweRankEmbed-Large).
**Ruled out.** SweRankEmbed-Small as the kit's model: the kit is given to other people, some commercial. 7 B and 1.5 B:
every span of a repository is encoded once and again when it changes, 11 to 50 times the 137 M cost, on users' cards
or processors. C2LLM-0.5B: trained at 1,024 tokens on snippet tasks with no issue data and needs remote code (notes
4.1). gte-modernbert-base: no code pairs stated and the same width as CodeRankEmbed, so nothing it can represent that
the code-trained model cannot.
**Choice.** CodeRankEmbed, used as is at A1.1's first test, then fine-tuned (M5). Qwen3-Embedding-0.6B is the one
runner-up, entered only if the tuned 137 M model's write-set recall at the cut stays below SweRankEmbed-Small's on
held-out repositories. SweRankEmbed-Small is a measuring arm, never shipped.
**Why.** CodeRankEmbed learned docstring-to-function matching (notes, CoRNStack 2.1), not a failure description to the
code a fix changes; benchmarks of that kind miss "requirement-driven repository search" (notes, CORE-Bench). Hence the
record's swing of +23 and -14 points against word search for retrievers used as they come. SweRank shows the gap closed
by tuning this very model on issue-fix pairs (notes 3, A.1); width, not depth, was the limit it found (notes D), which
is why the runner-up is the wider model. The arm tells whether our tuning reached what the published tuning reached.
**Rests on.** N 1.1; N 8.4; D 1.2; record: docs/program/hypotheses/one-model/facts/retriever-cards.md; record: research-tree/build/units/kit-design/P4.notes.md; record: docs/program/hypotheses/search-model/FACTS-MODELS-SO-FAR.md; assumption (CC BY-NC 4.0 allows a measurement in this research repository)
**Refuted if.** After tuning, the 137 M model's write-set recall at the cut on held-out repositories is below the
measuring arm's by more than the spread between repositories; then the runner-up is tuned by the same recipe.

### M4. The reader and the merge

**Depends on.** M2, M3.
**Alternatives.** Reader: none; gte-reranker-modernbert-base (150 M, Apache-2.0, pointwise); Qwen3-Reranker-0.6B (596
M, Apache-2.0, pointwise yes/no); CodeRankLLM (7.6 B, MIT, listwise); SweRankLLM (non-commercial). Merge: rank fusion;
a learned ranker on repository-relative features.
**Ruled out.** CodeRankLLM and SweRankLLM at use: 7 B and more fit the 12 GB card only quantised and take about 12.5 s
an item on an 80 GB card (notes G.1); listwise reading in one causal context sees candidates in an order (notes A.2).
SweRankLLM also by licence. Raw-count features in a learned merge: trees cannot go past the range they saw.
**Choice.** gte-reranker-modernbert-base at A1.2, fine-tuned (M5); Qwen3-Reranker-0.6B runner-up, as the record ruled.
Merge: rank fusion at A1.0; a learned ranker on per-channel rank, share of the repository's best and z-score from A1.1.
**Why.** A score built from two vectors computed apart cannot prefer between two candidates that look alike from
outside; reading the item text beside the span lets the text decide which part of the span matters. The record measured
107,943 against 34,628 tokens a second on the 12 GB card (3.1 times); in the kit every item of a job is read before its
split, so speed weighs more than in the pipeline's per-turn use.
**Rests on.** N 9.8; N 12.6; D 8.1; record: docs/program/hypotheses/one-model/facts/reader-cards.md; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; record: research-tree/build/units/kit-design/P4.notes.md
**Refuted if.** On held-out repositories A1.2's calibrated write sets give no fewer clashes or start tokens than A1.1's.

### M5. Tuning: what, on what data, how much, on which card

**Depends on.** M3, M4.
**Alternatives.** (a) none, models as they come; (b) per repository, on the user's own history; (c) once, across many
public repositories, whole repositories held out; data: SweRank's own set (no licence found), the published
SWE-Fixer-Train-110K (Python), a drawn multi-language set; with or without SweRank's consistency filter.
**Ruled out.** (b): a per-repository fit learns that repository's names (the stack-trace fine-tune's form), costs card
hours per user, and goes stale (60 days in the co-change paper). The consistency filter keeps only issues the base model
already finds (K = 20, notes 3.3), the cases least needing a model.
**Choice.** (c). Label: files and definitions the fix's diff wrote at its base commit, incidental files removed by rule;
query: the issue as first posted. Retriever: InfoNCE, 15 hard negatives from the same repository and snapshot (top of
words and of the base encoder) plus random ones from it, a second mining round with the tuned model, the file path
prefixed to each span, a negative masked when it scores above the positive plus 0.1 or changed with a right file soon
after. Reader: binary cross-entropy per span over its own shortlists. Data: SWE-Fixer-Train-110K first, then the drawn
multi-language set. Amount and card: the record's plan, about 150,000 examples twice for the retriever and 200,000
questions of 16 spans for the reader: about 13 h and 22 h on this PC's card at the measured 28,000 tokens a second, or
about 6 hours on three rented cards. Calibration per level and kind, on calibration repositories.
**Why.** Transfer needs the trained object to be coefficients that mean the same in any repository, learned across a
family; three repositories are no sample of it. Negatives must not be real answers (Qwen3's mask, notes 3.1). Same-
repository negatives and the path prefix are what moved CoRet's retrieval (notes 3.1, I); second-round negatives
SweRank's (notes E).
**Rests on.** N 8.1; N 8.4; N 13.6; D 2.7; D 6.1; D 9.1; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; record: research-tree/build/units/kit-design/P4.notes.md; count first: bytes, licence and repositories of SWE-Fixer-Train-110K from its metadata; assumption (gradient caching fits the SweRank batch in 12 GB)
**Refuted if.** The tuned models gain on held-out Python repositories and not on held-out repositories in other
languages (then the drawn set must widen first), or tuned and untuned score alike on held-out data.

### M6. How advice enters the kit

**Depends on.** M2; P1 D8, D9, D13; P3 D47, D48; P2's commit point.
**Alternatives.** (a) top k files; (b) a calibrated probability per file, cut by a rule computed from two costs; (c)
advice may only join items, never separate them; (d) advice may separate, inside an advice-free width ceiling.
**Ruled out.** (a): a fixed k ignores what a wrong file costs; a raw score read as a probability gives false safety.
(c): free-text items would never split at F1 and above, which removes the place advice pays.
**Choice.** (b) and (d). A file joins an item's predicted write set when p ≥ k_f / (k_f + k_m): k_f the cost of a false
edge (the width lost, bounded by the shorter item's time), k_m of a missed edge (P3's re-read plus one full check), both
the job's measured values or P1's cautious priors. The brief holds the files with p ≥ t / (t + C) (t a file's map
tokens, C a helper's search tokens per needed file). May read advice: batching and order of unclaimed items, the brief,
test order inside a run, which failures form one item, W_est up to the ceiling. May not: `rw` and `interferes` at the
commit point (the actual diff only), obligations, publication, closing, alpha, r_start, c_call, the cap, a stop.
**Why.** Sending a file costs t whatever happens and missing it costs C, so the cut is a computed parameter, as in the
record's pipeline. A false separation is met at the head by P3's interference check and costs one charged re-read; a
false join costs width the holder's bound already covers. The ceiling keeps the spend bound's allowance free of the model.
**Rests on.** D 2.7; record: research-tree/build/units/kit-design/P1-ACCOUNT-SPLIT.md; record: research-tree/build/units/kit-design/P3-CODE-FACTS.md; record: docs/program/learning/MECHANISMS-REASONING.md; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; count first: C for helpers, from helper transcripts held
**Refuted if.** P2's checker finds a state where `AdviceReady` changes a publication, an obligation or a balance; or
calibrated p on held-out repositories misses its share by more than twice.

### M7. How a wrong answer is found, and what it costs

**Depends on.** M6; P3's `rw`; P2's landing.
**Alternatives.** (a) trust advice for the job; (b) judge it at each landing against the item's own diff, log it, and let
the job's outcomes set the cut; (c) a human review of advice.
**Ruled out.** (a): a repository unlike the training family goes unnoticed. (c): a person in a loop the kit must run
without.
**Choice.** (b). At an item's first commit P3's diff replaces the advised write set (D47) and the program logs advised
against written: misses, extras, clashes the advice failed to predict, brief files read and not written. The job's own
outcomes join the calibration set with more weight and the cut is recomputed. Costs, each bounded: a false separation,
one re-read and one full check at the head; a false join, lost width, never past one session's path; a wrong brief, its
tokens plus the search a helper does today; late advice, nothing.
**Why.** A wrong guess is found at the first commit of the item that relied on it, the step that made it (R6), by a
fact. An aggregate hides the repositories it harms, so the log is kept per repository.
**Rests on.** D 7.3; D 7.4; record: research-tree/build/units/kit-design/P3-CODE-FACTS.md; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md
**Refuted if.** On held-out repositories the per-job update leaves the miss share above twice its target after the
first twenty items of a repository.

### M8. How it is shown before it enters

**Depends on.** M1 to M7; the integrator's three-arm plan (R11).
**Alternatives.** (a) the model's own scores (recall at k); (b) what each level changes in the seven measures, kit with
and without advice on the same jobs, held-out repositories, in order of cost.
**Ruled out.** (a) as the verdict: a better rank is worth nothing unless start tokens, clashes or redo fall; public
repositories are in the base models' pretraining (notes, CoRNStack 4.3.2), so scores there are upper bounds.
**Choice.** (b), in this order, as a plan. 1. No run, processor, data held: the share of helpers' pre-first-write tokens
spent before touching files they wrote (the most a brief saves); A1.0's write-set recall at the cut on the item's own
diff; recorded clashes A1.0 would have joined. 2. Card, inference only, about 0.8 GB of weights to fetch with his word:
the same counts at A1.1 as is, with the measuring arm. 3. Kit runs on held-out repositories, A0 against the best level
passing step 2, same jobs: start tokens and seconds, clashes and re-read tokens, redo, wall time, published items
passing, invented paths (zero by construction), per repository. A level enters if start tokens fall, clashes do not
rise, and no repository is worse than its A0 by more than A0's spread between repeats. 4. Tuning (M5) only if step 3
shows advice pays and step 2 shows the retriever short of the arm.
**Why.** A test runs only if its result can change what is done next: step 1 can stop everything for no tokens, step 2
decides whether tuning is needed before any card hour.
**Rests on.** D 6.1; D 6.2; D 7.1; D 7.2; D 7.3; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; record: research-tree/build/units/kit-design/P4.notes.md; count first: helper pre-first-write tokens on files later written, from held transcripts
**Refuted if.** Step 3 shows A1 lowering start tokens while raising redo by more than it saves.

### M9. Cost at use: processor, this PC's card, a rented card

**Depends on.** M2 to M4.
**Alternatives.** (a) one level for every machine; (b) the level set by the machine and a deadline computed per job.
**Ruled out.** (a): the reader on a processor would read about 215,000 tokens an item at an unmeasured, far lower rate;
a user with no card would wait, or get nothing.
**Choice.** (b). Processor: A1.0 at once (milliseconds a query); A1.1 once the span index exists (built in the
background; meanwhile A1.0). 12 GB card: A1.2; index at the measured 84 spans a second (about 2 minutes per 10,000 spans),
reader about 2 s an item, both models 2.2 GB peak; vectors 1.5 KB a span. Rented card: training only. No tokens at use;
the brief's tokens are charged to the helper's start. Deadline: advice not in when the split would start without it is
not used for that job's opening batches.
**Why.** The deadline adds nothing to the time before the split, so advice can only shorten a job's path.
**Rests on.** record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; count first: processor rates of the 137 M encoder and the 150 M reader on this PC; assumption (a 20-item job's advice fits inside its plan admission on the card)
**Refuted if.** Measured advice time on the card exceeds the plan admission's time on typical jobs, so the deadline drops it.

## Consistency across the decisions

- M1 and M6 agree: every question with an exact answer goes to P3; advice fills only the write set of items without an
  anchor, and never reaches the commit point. M2's levels and M9's machines are the same three steps.
- M3, M4 and M5 agree with the record's pipeline, changed in one place: a measuring arm (M3), and one order of tests
  (M8) that puts the as-is models before any tuning.
- M6 and P1: advice moves the opening width only inside an advice-free ceiling, so with or without the model the spend
  bound's allowance is at most E at that ceiling. P1 and the integrator must adopt the ceiling for this to hold.
- The one tension: M6 lets advice separate items, which P1's line 31 reads as touching "the regime's bound"; the
  ceiling is the resolution, and P2's `AdviceReady` property is its check.

## Candidates

Sizes from the hub metadata (parameters); licences from the metadata and the cards. "Kept" means kept in the running.

| model | source | parameters, fp16 size | licence | trained on | questions | tuning it needs | kept or ruled out |
|---|---|---|---|---|---|---|---|
| CodeRankEmbed | huggingface.co/nomic-ai/CodeRankEmbed | 137 M, 0.27 GB | MIT | 21 M docstring-function pairs, Stack v2, six languages; from Arctic-Embed-M-Long | item, error (meaning) | SweRank's recipe, M5 | kept: the retriever |
| SweRankEmbed-Small | huggingface.co/Salesforce/SweRankEmbed-Small | 137 M, 0.27 GB | CC BY-NC 4.0 | CodeRankEmbed + issue-to-function pairs, 3,387 Python repositories | item | none | measuring arm only; not shipped (licence) |
| gte-reranker-modernbert-base | huggingface.co/Alibaba-NLP/gte-reranker-modernbert-base | 150 M, 0.30 GB | Apache-2.0 | ModernBERT-base, GTE scheme (data not on card) | item, error (reader) | BCE on own shortlists | kept: the reader |
| Qwen3-Reranker-0.6B | huggingface.co/Qwen/Qwen3-Reranker-0.6B | 596 M, 1.19 GB | Apache-2.0 | Qwen3-0.6B-Base, yes/no on labelled pairs | reader | as above | kept: runner-up (3.1 times slower, measured) |
| Qwen3-Embedding-0.6B | huggingface.co/Qwen/Qwen3-Embedding-0.6B | 596 M, 1.19 GB | Apache-2.0 | 150 M synthetic then 12 M filtered pairs | retriever | SweRank's recipe | kept: runner-up (width), M3's condition |
| gte-modernbert-base | huggingface.co/Alibaba-NLP/gte-modernbert-base | 149 M, 0.30 GB | Apache-2.0 | general text (card) | retriever | | ruled out: no code pairs, no more width |
| C2LLM-0.5B / 7B | huggingface.co/codefuse-ai/C2LLM-0.5B | 497 M / 7.67 B | Apache-2.0 | 3 M snippet pairs, 1,024 tokens, LoRA | retriever | | ruled out: no issue data, short inputs, remote code, cost |
| bge-code-v1 | huggingface.co/BAAI/bge-code-v1 | 1.54 B, 3.1 GB | Apache-2.0 | code retrieval, 20 languages | retriever | | ruled out: 11 times the encoding cost |
| nomic-embed-code; SweRankEmbed-Large | huggingface.co/nomic-ai/nomic-embed-code; .../Salesforce/SweRankEmbed-Large | 7.07 B, 14.1 GB | Apache-2.0; CC BY-NC 4.0 | CoRNStack; issue pairs | retriever | | ruled out: 50 times the encoding cost; the second also licence |
| CodeRankLLM; SweRankLLM-Small/-Large | huggingface.co/nomic-ai/CodeRankLLM; .../Salesforce/SweRankLLM-Small | 7.6 B; 7.6 B / 32.8 B | MIT; CC BY-NC 4.0 | listwise, teacher orderings; issue pairs | reader | | ruled out at use: size, order effect; the second also licence |
| Qwen3-Reranker-4B / 8B | huggingface.co/Qwen/Qwen3-Reranker-4B | 4.0 B / 8.2 B | Apache-2.0 | as the 0.6B | reader | | ruled out: 8 GB and more on a 12 GB card |
| jina-code-embeddings 0.5b/1.5b; SFR-Embedding-Code 400M/2B | huggingface.co/jinaai/...; .../Salesforce/SFR-Embedding-Code-400M_R | 0.49 to 2.6 B | CC BY-NC 4.0 | code retrieval | retriever | | ruled out: licence |
| UniXcoder | huggingface.co/microsoft/unixcoder-base | about 125 M (assumption: not in the metadata) | Apache-2.0 | CodeSearchNet era | retriever | | ruled out: no repository-level training; superseded |
| SWE-Fixer-Retriever-7B | huggingface.co/internlm/SWE-Fixer-Retriever-7B | 7.6 B, 15 GB | MIT | 80 K Python issue-fix cases inside word search's top 30 | item | | ruled out: no scores, ceiling of word search's top 30, 7 B per item |
| LocAgent Qwen2.5-Coder-7B-CL / 32B-CL | huggingface.co/czlll/Qwen2.5-Coder-7B-CL | 7.6 B / 32.8 B | MIT tag / none | agent traces | item | | ruled out: turn loop, no scores; 32B no licence |
| CodeScout 1.7B / 4B / 14B | huggingface.co/adityasoni17/CodeScout-4B | 1.7 / 4.0 / 14.8 B | not stated | RL terminal agent | item | | ruled out: no licence, turn loop |
| CodeFuse-CGM-72B | huggingface.co/codefuse-ai/CodeFuse-CGM-72B | 72.7 B | Apache-2.0 | graph-integrated LLM | item | | ruled out: size |
| CoRet; SweRank+ (Multi, Agent) | arXiv 2505.24715; 2512.20482 | | weights not found | | item | | ruled out as models; CoRet's negatives and path prefix borrowed (M5) |
| stack-trace fine-tune (SAP); AutoCrashFL | arXiv 2501.18005; 2510.22530 | | no weights | one codebase's mutation-made crashes; agent | error | | ruled out: per codebase or loop; mutation-made labels kept as a data path if error counts fall short |
| co-change learning to rank (CoRanker) | arXiv 2411.19099 | random forest | no model | 150 Java projects, per project | change | | ruled out as a model; counts answer (M1) |

## Limits

P3's file was read for its hands and D47 to D49 only. gte-reranker-modernbert-base's card was not in F2; its facts are
the record's raw-card table. Every rate on a processor is unmeasured. The licence of models fine-tuned on public
issues and code is not settled by any source read here.

DONE
