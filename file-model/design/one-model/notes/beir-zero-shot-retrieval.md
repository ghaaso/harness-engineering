# Thakur et al., "BEIR: A Heterogeneous Benchmark for Zero-shot Evaluation of Information Retrieval Models" (arXiv 2104.08663, NeurIPS 2021 datasets track)

**What was read.** In part: abstract, sections 2 to 7 (related work, the benchmark's design, the set-up of the ten
systems, results and analysis, efficiency, annotation bias, conclusions), with long paragraphs cut at 600 characters in
the extraction; the appendices (per-dataset descriptions, the loss discussion of appendix H) were not read. Why this
source: the lecture notes (T) are silent on transfer to an unseen collection, which is the owner's first condition;
BEIR is the standard study of exactly that question for every form the notes describe. Cited below as **BEIR**.

## The mechanism studied

Ten retrievers trained on one collection (web passages, MS MARCO) are run unchanged on 18 collections of other domains
and tasks. Five forms: lexical (BM25); learned term weights (DeepCT, SPARTA) and document expansion (docT5query);
single-vector dense (DPR, ANCE, TAS-B, GenQ); late interaction (ColBERT); BM25 top-100 re-ranked by a cross-encoder.
Documents cut to their first 512 word pieces for every neural model (section 4).

## What each form can and cannot do when the collection is new (the paper's own reading)

- **In-domain strength does not predict transfer.** The paper's first finding, in its words: "In-domain performance is
  not a good indicator for out-of-domain generalization" (section 5, item 1). A form chosen by its score on the
  repositories it trained on can be the wrong form for an unseen one.
- **Single-vector dense retrievers break under a shift of domain or of task.** "Dense retrieval models ... perform
  strongly on certain datasets, while on many other datasets perform significantly worse than BM25"; they "underperform
  on datasets with a large domain shift" and on "task-shifts" (item 3). The mechanism: everything about a document must
  be compressed into one vector by a function fitted to the training distribution; a new vocabulary or a new kind of
  question lands where that function was never fitted. Counterexample in the paper: a biomedical collection (BioASQ)
  and an argument-retrieval task (Touche-2020).
- **Learned term weighting alone also breaks**: DeepCT and SPARTA "completely fail to generalize" (item 2), while
  document expansion keeps exact term matching and adds terms, and transfers. What transfers is what keeps the exact
  lexical match available.
- **Joint reading and late interaction transfer best.** The cross-encoder over BM25's top 100 does better than BM25 on
  16 of 18 collections and fails only on the two tasks "extremely different" from its training (item 4); ColBERT, whose
  token-level max-sim is "cross-attentional like", is close. Mechanism: the score is computed from token-level matches
  between this query and this document, so less has to be compressed in advance.
- **A dense retriever's loss decides odd biases.** One dense model prefers very short documents (median 10 words
  retrieved against 160 for another) because of its loss (item 6). For us: a retriever can learn to prefer small files,
  or files of a typical length, for reasons that have nothing to do with relevance.
- **Cost** (section 5.1, table 3, one million documents): the re-ranking set-up is the slowest (450 ms on a graphics
  card, 6,100 ms on a processor per query); BM25 20 ms on a processor; dense retrievers about 14 to 20 ms on a card,
  125 to 275 ms on a processor; ColBERT's index 20 GB against 0.4 GB for BM25 and 3 GB for dense. Our collections are
  thousands of files, not millions: at that size every form is cheap except the cross-encoder, whose cost is per pair.
- **Labels made by a lexical system penalise non-lexical systems** (section 6). Where candidates for labelling were
  pooled by term matching, documents found by a dense model were never judged and count as wrong; after judging the
  "holes", one dense model's score rose by 0.081 nDCG@10 and BM25's by 0.012 (table 4). Counterexample for us: our labels
  are the files a fix touched; a file that needed the change and was not changed counts as wrong for every model, and a
  model that finds such files is penalised. Our labels are not pooled by a retriever, so this bias is smaller for us,
  but the same "unjudged counts as irrelevant" assumption is there.

## What it means for the decisions

1. **The first stage on an unseen repository should keep an exact lexical channel.** A single-vector retriever alone is
   the form most exposed to a shift; for code the shift between repositories is a new vocabulary (identifiers, module
   names, domain words), exactly the case where dense vectors broke and exact matching held. So "one trained retriever"
   should be a retriever plus an exact match channel, or a form that keeps token-level matching.
2. **The reader (joint reading on a shortlist) is the part most likely to transfer**, by mechanism: it does not
   compress the file before it sees the question. This supports the second stage of the proposal.
3. **Selection of a form must be done on held-out collections** (here: held-out repositories), never on the
   repositories trained on (item 1). That is already rule 5 of our research method; BEIR is the evidence that it
   changes the answer, not a formality.
4. **What BEIR does not cover:** code, structured documents, history, or a query that is itself code (a diff). Its
   "domains" are text genres. Whether a repository not trained on is a shift of the BioASQ kind (new vocabulary) or a
   mild one is not settled by this paper; for code retrievers it is a count on our data (the gap between seen and unseen
   repositories, D12 of the data hypothesis).
