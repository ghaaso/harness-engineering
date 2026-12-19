# Tonellotto, "Lecture Notes on Neural Information Retrieval" (University of Pisa, MSc course, arXiv 2207.13443, 2022)

**What was read.** All of it, sections 1 to 6 (42 pages), from the PDF's own text. Not read: the reference list. Why this
source: it is teaching material for a graduate course and covers, in one place, every form the brief names as a rival
(cross-encoder, bi-encoder, late interaction, learned sparse retrieval) with the mechanism of each. Cited below as **T**.

## The mechanisms, in the notes' own frame

1. **Every ranking function is s(q, d) = f(eta(q), phi(d), psi(q, d))**: a representation of the query alone, of the
   document alone, of the pair, and an aggregation f. Classical BM25 has no psi (bag of words, hand formula). Learning to
   rank has all three as hand-made features (query-only, document-only, query-dependent) and learns f, for example with
   boosted trees. (T section 1, eq. 1, section 1.2)
2. **Interaction-focused (cross-encoder).** Query and document are one input; every document token can attend to every
   query token; a head on the [CLS] output gives the score. Trained as a binary classifier on (q, d+, d-) triples with
   cross entropy; "positive and negative triples in a pairwise independent fashion". (T 2.3 to 2.5)
3. **Representation-focused (bi-encoder, dense retrieval).** Query and document are encoded apart; the score is a dot
   product. Document vectors are computed once and stored; only the query is encoded at use. Trained with a softmax over
   one positive and k-1 negatives (noise-contrastive estimation, eq. 16-17). (T 3.1, 3.3, 4.1)
4. **Negatives decide what a bi-encoder learns.** Random and in-batch negatives give a loss "close to 0" and "contribute
   little to the training convergence"; hard negatives are top documents of a retriever (BM25, the model being trained,
   or another tuned model) that are not marked relevant. Hard-negative mining assumes the unmarked top documents are
   truly not relevant. (T 3.3)
5. **Multiple representations (late interaction).** ColBERT keeps one vector per token of document and query; the score
   is, for each query token, its best match among the document's tokens, summed ("sum maxsim", eq. 12). COIL restricts
   matches to the same token. Poly-encoders and ME-BERT keep m vectors per document. (T 3.2)
6. **Multi-stage pipeline.** A cheap first stage retrieves a candidate list (typically 1,000); the expensive
   cross-encoder re-ranks it. Cross-encoders "cannot scale to a large amount of documents": milliseconds for an inverted
   index over the whole collection against seconds per pair for a transformer (T 3.1, 4.1, figure 7).
7. **Learned sparse retrieval.** Three forms: document expansion (generate the queries a document answers and append
   them, doc2query); impact scores (a learned weight per term per document, stored in an inverted index, score = sum of
   impacts of the query's terms); sparse representation learning (SPLADE: project each token's output over the whole
   vocabulary, log(1 + ReLU), sum; a FLOPS regulariser pushes weights to zero; query expansion at use must be sparser).
   Motive: keep the inverted index and its speed while closing the vocabulary gap. (T 5)
8. **Long documents.** Inputs are capped (512 tokens in BERT); a long document is cut into passages, each scored with the
   query, and the scores pooled: first passage, max, or sum (FirstP, MaxP, SumP); training labels every passage of a
   relevant document relevant. (T 2.6)

## What each form can and cannot do for our task (issue, error or diff text to the files of a repository)

| form | can | cannot, with the counterexample |
|---|---|---|
| bag of words (BM25) | match exact identifiers, paths and error strings cheaply over every file; no training, so nothing to transfer | match a symptom to a file that never uses the symptom's words ("catalogue" against "directory", T 1.3): an issue saying "login hangs" with the fix in a session-timeout module |
| hand features + learned f (our trees) | combine any signal, including history counts, at almost no cost | the features are chosen by hand; the representations "do not carry any specific semantic meaning" (T 1.2), so text similarity enters only as whatever score was computed beforehand |
| bi-encoder | rank every file of a repository at use for the cost of encoding one query (file vectors cached and updated only when a file changes) | let the query condition how the file is read: one vector per file is fixed before the question is seen, so two questions that need different parts of a long file are scored against the same summary. This is the text-side twin of our graph models' fault (learning N 9.8: a score from two vectors each computed without the other) |
| late interaction | keep per-token matching (an exact identifier in the query finds its token in the file) while precomputing files | stay small: one vector per token of every file of every repository; the notes say such systems need compressed indexes and a second exact pass (T 4.6) |
| cross-encoder | read question and file together, so the question decides which part of the file matters | run over a whole repository: one forward pass per pair (T 3.1); so it must sit behind a first stage and cannot recover a file the first stage dropped |
| learned sparse | close part of the vocabulary gap and keep an inverted index, cheap on a processor | the notes give no account of transfer to a new vocabulary; code identifiers split into sub-words, and the choice of word or sub-word vocabulary changes the index (T 5.2) |
| passaging (MaxP) | a file longer than the input is still scored, by its best chunk | see a fix that spans the file: with MaxP the file is its best chunk; with FirstP a fault at the end of a long file is invisible |

## What it means for the decisions

- **The two-stage structure is not a design choice we make; it follows from cost.** If the reading of question and
  file together is wanted, it can only run on a shortlist (T 3.1, 4.1). So the real decisions are what the first stage
  is and what the shortlist must keep, because the second stage cannot recover a file the first dropped.
- **The cheap stage is a bi-encoder, a sparse index, or hand features read by a learned f.** The notes treat these as
  interchangeable ways of producing eta, phi and psi; nothing in them says a learned dense vector carries history. The
  decomposition s = f(eta, phi, psi) is the frame in which "history merged at the end as one score" is just one more psi
  feature to f. That frame is the coordinating session's proposal written in the course's terms, and it is also exactly
  our model A's first stage.
- **Negatives are the training decision that matters most for a retriever** (T 3.3). For us a hard negative is a file
  of the same repository ranked high by text or history that the fix did not touch; and "unmarked therefore not
  relevant" is wrong for us more often than for web passages (a file that needed changing and was not; MECHANISMS-DATA
  D 3.3 says the gap is not random).
- **The notes are silent on transfer to an unseen collection.** Nothing here says how a tuned bi-encoder or
  cross-encoder behaves on a collection unlike its training data. That has to come from another source (BEIR and the
  code-specific papers).
