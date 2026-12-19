# Rao, Chimalakonda, a controlled study of cross-project bug localisation with three architectures (arXiv 2610.17578, 2026)

**What was read.** Sections 1 to 3 in full (introduction, related work, study design: models, data, pipeline,
scenarios, metrics, the domain-gap probe, statistics); from the results 4.1.1 (overview) and 4.1.4 (zero-label use),
4.2.1 to 4.2.3 (target size, negative transfer, domain alignment); the discussion 5.1 to 5.3. Not read: 4.1.2, 4.1.3
(significance and win-loss detail), the end of 4.2.4, 4.3 (agreement between models, source selection), 4.4 (three
cases), 5.4 (threats), 6, the references; the numeric tables, which came through as cells without headers. Why only
these: the brief names the paper; the parts read carry its mechanisms (what transfers between repositories and why);
the parts left are statistics on the same findings. Cited figures are from the paragraphs, with the section.

## The mechanism

- **The setting.** Bug report text in, files of one Python project out, ranked. 13 projects (11 drawn from SWE-bench),
  35 K to 572 K lines, 122 to 1,356 bug reports each; reports whose fix touched over ten files dropped (section 3.3).
  63 directed source-to-target pairs.
- **One shared first stage.** Every file is embedded by a 1,536-dimension code embedder; files over 512 tokens are cut
  into chunks and **the chunk vectors averaged** into one file vector; top 300 by cosine similarity (sections 3.4, 3.5).
- **Three rerankers over the same 300.** BLAZE: the frozen embedder with two small trained adapters, scoring a file by
  its **best** chunk (max cosine). TRANP-CNN: a convolutional pair scorer with embeddings trained from scratch, margin
  loss. COOBA: a graph network over each file's syntax tree with word vectors, plus an adversarial term meant to make
  source and target look alike (section 3.2).
- **Four training regimes**: target only with 20 % of its labels; target with 80 %; source only (zero target labels);
  source plus the 20 % (section 3.6).
- **A domain-gap probe**: a linear classifier tells two projects' file vectors apart (section 3.8).

## What it can and cannot do, as mechanisms

1. **A file vector made by averaging its chunks is a poor first stage.** The averaged-vector ranking alone has a mean
   reciprocal rank of 0.029 (section 3.5), and recall in the top 300 falls to 31.3 %, 34.6 %, 45.5 % and 47.0 % on the
   four hardest projects (4.2.1). The authors attribute it to "chunk-embedding averaging diluting long files' signal"
   and say they did not test it. It is the mean of the learning file (N 9.5): a mean keeps only the proportion, so a
   long file whose one relevant chunk is among forty looks like a file with none. BLAZE's rescoring of the same pool by
   the best chunk is the repair the lecture notes call MaxP. **Counterexample for us:** a 3,000-line module whose
   failing function is 40 lines; averaged, it ranks below a short file that merely shares vocabulary.
2. **A learned pair score trained on one project does not carry to another; a pretrained similarity partly does.** With
   no target labels, the from-scratch scorer reaches 0.038 and the graph scorer 0.027, both near the first stage's
   0.029; the frozen embedder with adapters keeps about 78 % of what 20 % of the target's own labels give (4.1.4). The
   authors' reading: a scalar score learned on one project is "calibrated during training to the source project's
   ranking difficulty" and its "scale and decision boundary" do not transfer (5.2). That is our demand R3 (amounts in
   the repository's own scale) seen from the text side, and the trees' inability to extrapolate (D 8.1) in another
   form.
3. **Training on one source is a different regime from training on thousands.** Every result here is one source
   project, at most 1,356 reports. Negative transfer, the source making the target worse than its own 20 %, occurs in
   30.2 % of pairs for BLAZE and COOBA and 9.5 % for TRANP-CNN (4.2.2); the same pair helps one architecture and harms
   another. It cannot speak for a model trained on tens of thousands of examples from thousands of repositories
   (SweRank's regime), where no single source dominates.
4. **Any two codebases are near-perfectly separable.** The probe separates every pair at 0.976 to 0.997 accuracy
   (3.8): to a code embedder, each repository is its own domain. This is BEIR's warning in our own setting: a model is
   always used out of its training domain, so transfer must be designed for, not assumed.
5. **Where transfer gains, it gains least on large codebases.** BLAZE's gain over target-only training is positive for
   small targets and vanishes over 300 K lines (4.2.1), partly because the shared first stage's recall collapses there.
6. **The graph model over syntax trees (COOBA) transferred worst**, and its adversarial alignment needs target data to
   work at all (5.2). An argument by the authors, not a controlled result; it agrees with N 13.7 and N 9.10: features
   tied to a project's own identifiers and structure ("identifier namespaces, call-graph structures") do not carry.

## What it means for the decisions

- **First stage: score a file by its best chunk, never by the average of its chunks.** This is the most direct lesson
  of the paper and it costs nothing (same vectors, a max in place of a mean).
- **Start from pretrained retrieval weights and keep scores relative.** A reader trained from scratch, or a score
  whose scale is learned on a few repositories, does not transfer. The reader must start from a pretrained model and
  be trained across many repositories, and any learned merge of channels should take features expressed relative to
  the repository (ranks, shares, z-scores within the repository), not raw amounts.
- **Report per repository and count negative transfer.** A pooled gain can hide a third of repositories made worse.
  Our test of the one model must report the share of held-out repositories where it is worse than the plain baseline
  of that repository, not only the mean.
- **A graph network over code structure is not the vehicle for transfer.** Structure enters as cheap, explicit links
  between candidate files (LocAgent's second hop), not as a learned network over each repository's syntax.
