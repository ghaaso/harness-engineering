# One model for "which files": issue, error or change text in, ranked files of any repository out (2026-11-30)

Standing: a hypothesis for the owner to see before anything is built, trained or run. Brief:
`docs/program/hypotheses/one-model/BRIEF.md` (his words there outrank this file). Written by two designer sessions in
turn: the first read four sources and stopped at its window ceiling; the second read docs/program/learning/ in full and
four more sources, and wrote this. Notes, one per source: `docs/program/hypotheses/one-model/notes/`.
Not reached by a graph of thoughts: one reading round, each decision weighed by one designer against the notes and the
learning files; no thoughts scored or combined as records.

## The answer in short

1. All three questions become one: a piece of text (the issue, the error, or the diff so far) plus the paths it names.
2. Stage 1, cheap, every file, no GPU needed: exact names, word search, one small trained text retriever that scores a
   file by its best chunk, history counts, and one-link neighbours; a small learned ranker merges them into a top 50.
3. Stage 2, one trained reader (a cross-encoder of about 0.5 B) reads the question beside each of the 50 files, with
   that file's history and link facts written in as short text, and orders them; the coding agent gets the top 10.
4. Two trained parts, both trained once across hundreds to thousands of repositories, nothing trained per repository.
5. The graph network (model B) goes; the graph's real job (the second hop from symptom to cause) is a deterministic
   expansion of the shortlist. History stays as counts, because a text model cannot be trusted to count.
6. Likely gain: issue questions that do not name a file (good odds); error questions (good once data exists); the
   change question (modest: history already decides most of it; text helps the 21 to 66 % of files history never saw).

## Shortfalls and limits, said first

- **Two sources were not read**: BLAZE (2407.17631) is known here only from the cross-project study's description of it
  (a frozen code embedder with small adapters, a file scored by its best 512-token chunk); the co-change ranking paper
  (2411.19099) was not opened. History decisions rest on our own counts instead (`record:` entries below).
- **No source tests the change question as text.** Every published form here is issue text to code. The change
  question's design is carried over by argument, and is the least supported part.
- **Every published result is public Python, mostly before the models' training cut-off.** Two sources show the drop on
  newer issues (LocAgent's Loc-Bench) or suspect recall of public code (CoRNStack, section 4.3.2). Any figure from them
  is an upper bound for an unseen private repository.
- **Costs at use are estimates from model sizes, not measurements**; the first counts below measure them.
- **The error question has no labelled data of ours.** Its design is the issue design with a trace parser in front; its
  quality cannot be predicted until the count of available (error, fix) pairs is made.
- **"One model" in the strict sense is not what the reasoning gives.** One network for everything would have to count
  history from text, which a transformer's weighted means do not do reliably (N 9.5, N 12.6), and would have to read
  every file of a repository per question, which no reader can afford (T 3.1 in the lecture notes). The fewest parts the
  reasoning allows are two trained models plus fixed channels: four parts where the current plan has six.

## The design

**What enters.** One question record: `kind` (issue | error | change), `text` (issue body as first posted; error output
or stack trace; the unified diff of the file changed so far), `named` (paths and symbols the text names exactly, found by
a dictionary of the repository's paths and top-level names; for an error, the files of the trace frames; for a change,
the changed file itself), and the time of asking (everything below uses only what existed then: D 9.1).

**Stage 1: recall, on the processor, for every file.**
- Channel E (exact): files in `named`, and files defining a symbol in `named`.
- Channel L (words): BM25 over each file's path split into words plus its content, as chunks; file = best chunk.
- Channel S (meaning): one bi-encoder of 137 M to 600 M parameters, tuned on our three question kinds; file vectors precomputed per chunk and refreshed only for changed files; file = best chunk (MaxP),
  never the mean of its chunks (the cross-project study's mean-of-chunks first stage: MRR 0.029).
- Channel H (history): for files in `named`, co-change counts weighted by one over the commit's size and decayed by age
  (our record's best counting form), plus each file's recency of change.
- Channel G (links): import and call neighbours, one hop, of the files in `named` and of the top 10 by E, L and S.
- Merge: a small learned ranker (boosted trees or a linear model) over these channels expressed relative to the
  repository (rank of the file in each channel, share of the repository's maximum, z-score within the repository), never
  raw counts. Output: the top 50 files. This is model A's first stage with channel S added and its features made
  relative.

**Stage 2: precision, on the 12 GB card, for 50 files.** One cross-encoder (about 0.5 B parameters, started from a
pretrained retrieval reranker) reads, per file, one input of at most 1,024 tokens:
`[kind] question text (cut to 384 tokens) [SEP] path | facts | best chunks of the file`, where `facts` is a short line
the pipeline writes: "changed with the named file 7 times in 2 years, last 3 weeks ago; imported by the named file;
in the trace at frame 2". It returns one score per file; the 50 are ordered by it, with the stage 1 score as a tie
break. Listwise reading (several files in one input) is the stronger form (SweRank+ note) and is the alternative held in
reserve (decision O6).

**How each question enters.** Issue: text is the issue; `named` is what it names (about half of public issues name the
file: Agentless 6.1). Error: text is the error message plus the trace with paths kept; `named` is the trace's files in
the repository (outside frames dropped). Change: text is the diff of the changed file (added and removed lines with
their context, its path, and the commit message if one exists yet); `named` is that file; channel H is strongest here.

**Cost at use (estimates, to be measured).** Stage 1: one encoding of the question by the small retriever (tens of
milliseconds on the card, a few hundred on the processor) and look-ups over precomputed vectors and counts. Stage 2:
50 inputs of up to 1,024 tokens through a 0.5 B model, about 50 K model tokens of a small local model, on the order of
one second on the 12 GB card. The coding agent's model reads none of it: it receives ten paths, about 150 tokens. The
index costs one encoding pass over a repository's files once, then only the files that change.

## The graph of decisions

O1 (what the question is) feeds every other decision. O2 (first stage) and O3 (history) and O4 (links) together set
what the shortlist can hold; O5 (the reader) can only reorder what they keep. O6 (training data and loss) serves O2 and
O5. O7 (sizes) follows from O5, O6 and the two cards. O8 (tests) checks all of them and decides whether O5 stays.

### O1. What the question is to the model

**Depends on:** nothing; the three questions of the brief.

**Alternatives:** (a) three separate models, one per question; (b) one text-to-files model with the question kind as a
token and the named paths as an exact channel; (c) a structured query per question (the changed file id for the change
question, text for the others), as models A and B do now.

**Ruled out:** (a): three times the training and upkeep, and the error question has too little data to train its own
model; the issue and error questions differ only by the kind of text. (c) for the change question alone: it throws away
the diff's text, the one input that has moved a result past counting in our record.

**Choice:** (b). One record with `kind`, `text`, `named`, time.

**Why:** the three questions share the mechanism "text describing a need, files that answer it" (T 1: s = f(eta(q),
phi(d), psi(q, d))). A diff is text in the code's own vocabulary, closer to the files than an issue is, so it is the
easiest of the three for a text model. Named paths are pulled out because they carry most of the signal when present
(LocAgent table 6: removing exact search costs the most) and a dense vector blurs them. Wider training on more kinds
helped each kind in SweRank+ (section 5.2.2): one model trained on all three is expected to help the error question,
which has the least data.

**Rests on:** T 1; notes/locagent.md; notes/agentless-localisation.md; notes/swerank-plus.md; record:
docs/program/hypotheses/search-model/FACTS-MODELS-SO-FAR.md (the diff-text result).

**Refuted if:** on held-out repositories, the one model trained on all three kinds is worse on any kind than the same
model trained on that kind alone (count first: train both only after the counts of O8).

### O2. The first stage

**Depends on:** O1.

**Alternatives:** (a) word search only (BM25 over paths and content); (b) one tuned bi-encoder only (SweRank's
retriever); (c) late interaction (one vector per token, best match per query token); (d) learned sparse retrieval
(learned term weights in an inverted index); (e) several channels merged by a small learned ranker (the design);
(f) a small agent that searches (LocAgent, a tuned 7 B model).

**Ruled out:** (b) alone: a single vector per file is fixed before the question and blurs exact identifiers; it breaks
first under a shift of domain (BEIR note), and every repository is its own domain to a code embedder (the cross-project
study's probe: any two codebases separable at 0.976 to 0.997). (c): one vector per token of every file of every
repository; storage and a second exact pass (T 3.2, 4.6) for what channels E and L already give. (d): no account of
transfer to a new vocabulary of identifiers (T 5); it remains a later substitute for channel L, not a new part. (f):
hundreds of thousands of model tokens and several rounds per question (LocAgent table 5, my arithmetic), the cost we
mean to save; and it returns a handful of files, not a ranking.

**Choice:** (e), with channel S as a bi-encoder scored by the best chunk.

**Why:** the first stage decides what the reader can ever see (T 3.1), so recall across all kinds of evidence matters
more than its order. Each channel catches what the others miss: exact names (the half of issues that name the file),
words over paths (Agentless: paths alone found the right file in 78.7 %, merged with embeddings 81.7 %), meaning over
content (SweRank: a tuned 137 M retriever transfers across repositories), history and links (below). The merge must
take relative features because a score learned on one set of repositories keeps that set's scale (the cross-project
study: a from-scratch scorer trained on one project ranked another at 0.038, near no learning; D 8.1 for trees).

**Rests on:** T 3.1, T 3.3; notes/beir-zero-shot-retrieval.md; notes/swerank.md; notes/cross-project-bug-localisation.md;
notes/agentless-localisation.md; N 3.1, N 8.4 (transfer of coefficients, not identities); D 8.1.

**Refuted if:** on held-out repositories, the union of the channels does not reach the right files in the top 50 for at
least 85 % of the right files (then stage 1 is the bottleneck and the reader cannot help); or channel S adds no recall
at 50 over E + L + H + G on the questions that name no right file (then drop S and keep the stage untrained).

### O3. History

**Depends on:** O1, O2.

**Alternatives:** (a) left out (SweRank, LocAgent, Agentless have none); (b) counts as a channel and as features of the
merge (decayed, one over commit size, from the named files); (c) counts written as text facts for the reader; (d) a
learned model over the change history (our graph and temporal models; model B).

**Ruled out:** (a): history is where most of the change question's answer lies in our record, and a fix that by habit
touches a migration and a fixture has no text or link path to them (notes/locagent.md, counterexample 3). (d): every
learned model over history in our record ended near counting, for reasons stated in the material (COMPARISON section 2:
one vector per file fails R1, a mean cannot count, R2); and right files did not lift each other through history and
links (record: PRF null).

**Choice:** (b) and (c) together: counts enter stage 1 as a channel and as relative features, and reach the reader as
one line of text per file.

**Why:** a sum keeps a multiset, a mean or attention does not (N 9.5); so the counting is done by the pipeline, exactly,
and the models receive its results. Weighting by one over commit size is the design-based correction of the inclusion
bias of large commits (D 2.9, D 3.2; COMPARISON D-d). Giving the reader the facts as text lets it weigh history against
the question's words per file, which the merge cannot do because it has no view of the text.

**Rests on:** N 9.5; D 2.9; D 3.2; record: docs/program/learning/COMPARISON-WITH-OUR-WORK-2026-11-25.md (R2, D-d);
record: docs/program/hypotheses/hybrid-counts/PRF-SCORING-2026-11-30.md; record:
docs/program/hypotheses/hybrid-counts/COUNTS-2026-11-30.md.

**Refuted if:** on the change question, the reader with the history line does no better than the stage 1 merge alone
(history already decided it; the reader is then for the other two questions only); or the reader ranks a file higher
when its history line is removed in more than chance share of right files (it is not reading the line).

### O4. Cross-file links

**Depends on:** O2.

**Alternatives:** (a) none; (b) one-hop expansion of the shortlist along imports and calls from the named and top
files, and the link stated as a fact for the reader; (c) a graph neural network over the code graph (COOBA-like; model
B's graph part); (d) an agent that walks the graph (LocAgent).

**Ruled out:** (c): a network over each repository's own structure is the form that transferred worst between projects
(the cross-project study, section 5.2), and it gives each file one vector from its own surroundings, which cannot say
how the file stands to this question (R1; N 9.4, N 9.8). (d): cost (O2, alternative f).

**Choice:** (b), one hop.

**Why:** what the graph supplies in the published work is the second hop from what the question names to the cause
(SweRank+'s worked case; LocAgent's distance measure). A deterministic one-hop expansion puts those candidates in front
of the reader at no model cost; LocAgent's own ablation keeps most of the file-level effect with one hop (86.86 against
88.32 file Acc@5) and loses little without the walk at all (86.13). Marking the link relative to the named file in the
reader's input is the "describe the candidate relative to the question" remedy (N 9.10 marking the root; N 10.5).

**Rests on:** notes/locagent.md; notes/swerank-plus.md; notes/cross-project-bug-localisation.md; N 9.4; N 9.10; N 11.3;
record: docs/program/hypotheses/hybrid-counts/PRF-SCORING-2026-11-30.md (links lift little in aggregate).

**Refuted if:** the expansion adds under 2 % of right files to the top-50 union on held-out repositories (then drop G
as a channel and keep only the link fact for the reader); or two hops add more than one hop on errors (then the error
question needs two).

### O5. The second stage (the reader)

**Depends on:** O2, O3, O4.

**Alternatives:** (a) none: the stage 1 merge is the answer (model A as it is); (b) a pointwise cross-encoder of about
0.5 B reading question and one file at a time; (c) a listwise reader of 7 B or more reading the question and ten files
at once (SweRank, CoRNStack); (d) a long-context model reading many whole files; (e) a small agent loop.

**Ruled out:** (c) at use: about 78,000 prompt tokens and 12.5 s per issue on an 80 GB card for one pass (SweRank
appendix G), a third of an agent, and only quantised on the 12 GB card. (d): context rots with length (Agentless 5.2.1:
whole files found fewer right elements than skeletons) and costs the full repository per question. (e): cost (O2).

**Choice:** (b), started from a pretrained retrieval reranker, its input carrying the path, the best chunks and the
history and link facts. (c) is used only as a teacher in training (O6), never at use.

**Why:** reading question and file together is the only form in which the question decides which part of the file
matters (T 2.3); a single vector cannot (T 3.1, R1). The published gains of joint reading sit where words do not match
and fixes span two or three places (SweRank 5.3.5, 5.3.6), which are exactly the cases our trees cannot reach because
their text features are fixed in advance (D 9.2). A pointwise reader cannot compare candidates, which is the price paid
for a cost of about 50 small passes; the facts line gives it the comparison history and links supply. Starting from
pretrained weights is required: a pair scorer trained from scratch does not transfer between repositories (the
cross-project study, 4.1.4).

**Rests on:** T 2.3, T 3.1; notes/swerank.md; notes/cornstack.md; notes/agentless-localisation.md;
notes/cross-project-bug-localisation.md; D 9.2; record: docs/program/hypotheses/search-model/FACTS-MODELS-SO-FAR.md
(the earlier readers' null was on commit messages that named a file in about a third of cases, three repositories).

**Refuted if:** on held-out repositories and on questions dated after the base model's cut-off, the reader does not
raise the share of right files in the top 10 over the stage 1 merge on the questions that name no right file. Then the
design stops at stage 1, and the reader is not built at the larger size.

### O6. Training data and loss

**Depends on:** O1, O2, O5.

**Alternatives for data:** (a) our three repositories only; (b) many public repositories drawn by a stated design,
whole repositories held out; (c) a published training set of issue-fix pairs (SweLoc-style). **For labels:** keep all
files of a fix; or drop incidental files (lock files, generated files, formatting-only edits); or SweRank's consistency
filter (keep a question only if a pretrained embedder already finds its answer in the top 20). **For loss:** in-batch
negatives only; same-repository hard negatives; a large teacher's orderings distilled into the small reader.

**Ruled out:** (a): three repositories are no sample of repositories (COMPARISON D-b; D 1.2). The consistency filter:
it keeps only questions whose answer the text already finds, the cases we need least (notes/swerank.md, point 1;
notes/cornstack.md, point 1). In-batch negatives alone: a loss near zero that teaches little (T 3.3).

**Choice:** (b) with (c) where it can be had, under the owner's word for any download: issue questions from issues
linked to the pull request that closed them (first-posted text; files of the fix at the base commit); change questions
from commit history (for each eligible commit, each changed file's diff as the question, the other changed files as
answers: free labels, millions of them); error questions from issues and pull requests whose text holds a stack trace
or failing test output, and later from running a repository's tests at the commit before a fix in a container. Labels
lose incidental files by rule, never questions by a filter. Retriever: InfoNCE with in-batch positives and 15 hard
negatives from the same repository and snapshot, sampled by a softmax with a falling temperature (CoRNStack's
curriculum), excluding as false negatives any file that changed with a right file within the next few commits. Reader:
softmax cross-entropy over each question's own stage 1 shortlist (so it learns the first stage's mistakes), with all
right files as positives; optionally a large reader's scores as soft targets.

**Why:** the data step moved results most in every source read (CoRNStack table 4: filter and hard negatives, not
size; SweRank 5.3.1; SweRank+: widening repositories and languages helped the original ones). The repository is the
unit of sampling for a model that must work on an unseen repository (N 8.1, 8.4; D 2.7). Negatives must be real
non-answers (N 13.6), and "not changed in this commit" is a weaker non-answer for us than for web pages (D 3.3), hence
the guard.

**Rests on:** notes/cornstack.md; notes/swerank.md; notes/swerank-plus.md; T 3.3; N 8.4; N 13.6; D 1.2; D 2.7; D 2.9;
D 3.3; record: docs/program/learning/COMPARISON-WITH-OUR-WORK-2026-11-25.md (D-a, D-b, D-f).

**Refuted if:** the retriever trained with the false-negative guard is no better than without it on held-out
repositories (the guard is noise); or the share of usable (error, fix) pairs in the drawn repositories is under a few
thousand (count first), in which case the error question is served by the issue model plus the trace channel, untrained.

### O7. Sizes, for training on the rented cards and for use on the 12 GB card

**Depends on:** O5, O6.

**Alternatives:** retriever 137 M, 600 M or 7 B; reader 0.5 B, 1.5 B or 7 B.

**Ruled out:** a 7 B retriever: its file vectors cost about fifty times a 137 M model's to build and refresh for every
repository, and nothing read shows the extra size is needed once the small one is tuned; a 7 B reader at use (O5).

**Choice:** retriever 137 M first (600 M if O8's first test shows the small one short on recall); reader about 0.5 B;
both trained full, not by adapters, on the three rented cards in one eight-hour block, the retriever first.

**Why:** task data moved a 137 M retriever to the region of an untuned 7 B one (SweRank table 1); dimension mattered
more than depth (SweRank appendix D: 1,024 to 64 numbers cost about 15 points), so the vector stays at full width. At
use, both fit together on the 12 GB card with room for the index. Whether eight hours on three cards covers both is a
count (examples times passes times tokens), made before renting.

**Rests on:** notes/swerank.md; N 1.1 (a larger class is not better); record: research-tree journal r58-0113 (the
rented cards); assumption (the token throughput of the rented cards).

**Refuted if:** the 600 M retriever adds more than the 0.5 B reader on held-out recall at 50 (then the money belongs in
the first stage); or measured stage 2 time on the 12 GB card exceeds about 2 s per question (then cut the shortlist to
30 or the input to 512 tokens).

### O8. Tests of generalisation and of memorisation of public code

**Depends on:** O1 to O7.

**Alternatives:** a random split of questions; a split by time; a split by repository; both together; public
benchmarks.

**Ruled out:** a random split of questions (leaks the same repository and later facts into training: D 6.2); public
benchmarks as the main test (their repositories and fixes are in every pretrained model's corpus: notes/locagent.md
point 4, notes/cornstack.md point 3).

**Choice:** whole repositories held out of all training, and within them only questions dated after both the training
data's cut-off and the base models' pretraining cut-off; the owner's private repositories (never public, so never in
any pretraining) as the cleanest test; reporting per repository, per question kind, and split by "the question names a
right file" or not; the share of held-out repositories where the pipeline is worse than plain counting plus word search
on that repository (negative transfer, which reached 30 % of pairs in the cross-project study). Memorisation probe: the
same held-out public repositories scored on questions before and after the base model's cut-off; and the same questions
with paths renamed consistently (a model that knows the public repository by heart loses more than one that reads).

**Why:** a model meant for any repository is tested on repositories it never saw, at times after it was trained (D 6.1,
D 7.1); an aggregate hides the repositories it harms (D 7.3).

**Rests on:** D 6.1; D 6.2; D 7.1; D 7.3; notes/locagent.md; notes/cornstack.md; notes/cross-project-bug-localisation.md.

**Refuted if:** the gain over the baseline on held-out repositories before the cut-off is more than twice the gain
after it (the gain is largely recall); or renamed paths cost the pipeline more than a quarter of its gain.

## Consistency across the decisions

- O1's exact channel and O2's merge agree: named paths are never left to a vector. O3 and O5 agree: counts are computed
  exactly and given to the reader as facts; no model is asked to count. O4 and O5 agree: links bring candidates to the
  reader and say how each stands to the question; no network embeds the graph.
- O5 depends on O2: if O2's refutation holds (union recall at 50 under 85 %), the reader is not worth building, and
  that is checked first by counting, before any training.
- O6 and O8 share one rule: the repository is the unit; nothing about a held-out repository or a later time reaches
  training.
- The one tension: O1 joins the change question to the text model while O3 says history decides most of it. The
  design resolves it by letting the reader see both; O3's refutation says when the change question should bypass the
  reader.

## What it replaces, and what stays

- **Model A** (the boosted-tree ranker over pair features, `docs/program/hypotheses/MODEL-HYPOTHESIS-2026-11-26.md`)
  **stays as stage 1's merge**, changed in two ways: channel S (the trained retriever) is added, and its features are
  made relative to the repository.
- **Model B** (the graph-transformer hybrid of the same file) **is dropped as a model.** Its jobs move: reaching files
  history never saw goes to channel S and the reader; the second hop goes to the one-hop expansion; relating a candidate
  to the question goes to the reader's joint reading and the facts line.
- **New**: the trained retriever and the reader, and the training tables for issue (linked issues, not commit
  messages), change (diff text, which needs the change content stored: COMPARISON D-a) and error questions.
- **The data hypothesis stays in its main lines**: many repositories by a stated design, held out whole (D-b); the change
  content stored (D-a); one training table per question (D-f). It gains the issue-to-fix and error-to-fix tables, the
  label rules (incidental files out, no consistency filter) and the false-negative guard.

## Predictions, refutations and the counts to make first

**Predictions (to be checked on held-out repositories, after cut-off):**
1. Issue questions that name no right file: the reader raises the share of right files in the top 10 clearly over
   model A; this is where the gain is most likely (SweRank's transfer; our null was on commit messages).
2. Error questions: the trace channel alone finds the frame's files; the gain from the reader is on the cause one link
   away, so most of it comes from O4's expansion plus O5.
3. Change question: little gain on files with joint history; a real gain on the 21 to 66 % of right files without it,
   because the diff's text is the only evidence for them (the one past-the-line result in our record came from it).
4. Cost at use: under 2 s and no tokens of the coding agent's model per question; ten paths returned.

**Counts first (no training; each decides the next step; reading data already held needs no word, any download does):**
1. Union recall at 50 of channels E, L, H, G (untrained) on our repositories, per question kind and per "names a right
   file": if under 85 %, work on stage 1 before any reader (O2).
2. On the change question, the rank under channel L of right files that have no joint history with the changed file:
   if they are mostly beyond 200, the text route to them is weak and prediction 3 is unlikely.
3. How many (issue, linked fix) and (error, fix) pairs exist in a candidate draw of public repositories (from metadata,
   before any download of code), to size O6 and O7.
4. Time and memory of an off-the-shelf 0.5 B reranker on 50 inputs of 1,024 tokens on the 12 GB card (an inference run:
   needs the owner's word).
5. Examples, passes and tokens for training both models, against three cards for eight hours.

**What would stop the design:** count 1 under about 70 % (no reader can recover what is not shortlisted); or, after
training, prediction 1 failing on held-out repositories after the cut-off (then the trained text parts do not earn
their GPU time, and model A with channel L stays the answer).

## Sources

**Read in full:** Tonellotto, lecture notes on neural information retrieval (teaching material; every form in one
frame); BEIR (how retrievers fail to transfer); SweRank (the closest published form); SweRank+ (wider data, the agent
rival); LocAgent (code links and the small-agent rival); CoRNStack (the data recipe behind code retrievers). Notes for
each in `notes/`.
**Read in part:** Agentless, its localisation part only (the rest is repair); the cross-project bug localisation study
(2610.17578), its design, main results and discussion (the rest is statistics on the same findings).
**Left out, with the reason:** BLAZE (2407.17631): fetched, not read for want of window; its mechanism is known from the
cross-project study and the decisions do not rest on it. The co-change ranking paper (2411.19099): fetched, possibly
partial, not read; history decisions rest on our own counts. Late interaction (ColBERT), learned sparse retrieval
(SPLADE) and generative retrieval papers: their mechanisms were taken from the lecture notes, which suffice to rule them
in or out at this stage. GREPO and the other neighbours: read earlier for `PRIOR-WORK-2026-11-30.md`.
