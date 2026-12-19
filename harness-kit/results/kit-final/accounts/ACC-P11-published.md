# Account P11: published, engineered systems (step 2 of the kit's final-design round)

Reader P11, 10 December 2026. Field: published, engineered systems; existing account
`research-tree/build/units/kit-redo/FIELD-PUBLISHED-SYSTEMS.md`, which names both texts only in its list of folders
not written up (line 182 to 183) and holds no entry for either. Every entry below is therefore new. Each system is
written in its own terms; nothing is carried over. A figure is the paper's own claim under its own conditions.
Places are line ranges of the plain copy `text.txt` in the text's folder under
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\`. Where the plain copy lost a
symbol (Greek letters, fractions in Algorithm 1 of X-069), the symbol was recovered from the PDF (pages 15 to 16,
`pdftotext -enc UTF-8`) and the place is still the plain copy's line range.

| id | key | lines in the plain copy | lines read | entries written |
|---|---|---|---|---|
| X-069 | ai-paperqa2 | 1435 | 1 to 1435 (all; reference lists read as lists) | 19 (P11-1 to P11-19) |
| X-064 | ai-crispr-gpt | 1337 | see below | see below |

---

# X-069. PaperQA2, WikiCrow, ContraCrow (Skarlinski and others, arXiv 2409.13740v2, 2024; folder `ai-paperqa2`)

## P11-1. Retrieval and answering cut into tools that an agent calls in any order (X-069 ai-paperqa2)
- What it is: "PaperQA2 is a RAG agent that treats retrieval and response generation as a multi-step agent task
  instead of a direct procedure. PaperQA2 decomposes RAG into tools, allowing it to revise its search parameters and
  to generate and examine candidate answers before producing a final answer" (lines 91 to 93). Four tools: Paper
  Search, Gather Evidence, Generate Answer, Citation Traversal (lines 94 to 108, 619 to 621). The cause of the gain is
  given as recall: the agent "can return to and change keyword searches (paper search tool calls) after observing the
  amount of relevant papers it finds" (lines 138 to 139). A non-agentic version "had a hard-coded sequence of actions
  (paper search, gather evidence, then generate answer)" (lines 136 to 137).
- Law: none stated as a formula. The tools share one state: "The top ranked contextual summaries are stored in the
  agent's state for later steps" (lines 100 to 101); "variables like {status} are included to represent the current
  state to the agent" (line 670).
- Sizes: the non-agentic system "had significantly lower accuracy (t(3.7) = 3.41, p = 0.015)" (line 137). Highest
  accuracy runs: "1.26 ± 0.07 (mean ± SD) searches per question, and 0.46 ± 0.02 (mean ± SD) citation traversals per
  question" (lines 149 to 150). Papers parsed and used per LitQA2 question: "14.5 ± 0.6 (mean ± SD, n = 3)" (line
  110). The orchestrating model "was always fixed to gpt-4-turbo-2024-04-09" (lines 598 to 599). Cost per query "$1
  to $3" (line 357).
- Conditions: the task is retrieval from the whole literature, where "finding the correct paper for a task often
  requires iterating and revising queries" (lines 89 to 91).
- Cannot do: the open-source package "does not include the Grobid parsing code, access to non-local full-text
  literature searches, or the citation traversal tool" (lines 560 to 561); "PaperQA2 is expensive compared to lower
  accuracy commercial systems" (line 356).
- Depends on: P11-2, P11-3, P11-5, P11-6, P11-7.
- Place: section 2, lines 86 to 108; section 3, lines 135 to 151; section 8.1, lines 587 to 621.

## P11-2. Search by agent-written keywords, then parse, chunk and embed the candidates (X-069 ai-paperqa2)
- What it is: "the agent model transforms the user request into a keyword search that is used to identify candidate
  papers. The candidate papers are parsed into machine readable text, and chunked for later usage by the agent"
  (lines 94 to 96). The query form the agent is given: "[query], [start year]-[end year]" (lines 681 to 684). Ranked
  results are matched to the user's own paper repository "or can be retrieved on-the-fly if open-access or partner
  links exist"; papers not reachable are skipped (lines 578 to 583). Each chunk gets "a hybrid implementation which
  concatenates a dense and sparse, keyword based embedding model" (lines 689 to 690).
- Law: none stated beyond the embedding construction: text-embedding-large-3 "concatenated with a normalized 256
  dimension vector which used modulus-encoding to extract a hot-encoded keyword from the tokenization integers"
  (lines 690 to 693).
- Sizes: candidate list "default of 12" (line 686); sparse part 256 dimensions (line 691); chunk overlap "fixed at
  750" characters (lines 635 to 636); `docs_index_mmr_lambda` 0.9 for WikiCrow "to promote diversity of sources",
  1.0 for LitQA (lines 623 to 625).
- Conditions: "the search services will have access to a larger corpus of works than is available to us ... in these
  cases the system will simply skip these papers and they are not used" (lines 581 to 583). Section chunking
  ("one chunk per section where possible") "is only supported via ... grobid" (lines 638 to 643).
- Cannot do: "the 'Paper Search' tool is limited by access to full text repositories of scientific papers, often
  bound by licensing agreements. The included implementation only works from local files" (lines 576 to 577); a
  stub is shipped "with directions for users to implement their own retrieval" (lines 583 to 585).
- Depends on: P11-10 (parsing).
- Place: section 2, lines 94 to 97; section 8.1 and 8.1.1 "Paper Search Tool", lines 576 to 585, 623 to 643, 673 to
  694.

## P11-3. Two-stage evidence gathering: vector top-k, then an LLM summarises and scores each chunk in parallel (RCS) (X-069 ai-paperqa2)
- What it is: Gather Evidence "first ranks paper chunks with a top-k dense vector retrieval step, followed by an LLM
  reranking and contextual summarization (RCS) step. RCS prevents irrelevant chunks from appearing in the RAG context
  by summarizing and scoring the relevance of each chunk" (lines 97 to 100). The query is embedded the same way and
  matched by cosine similarity (lines 698 to 701). RCS is "mapping an LLM completion across each top-k chunk"; each
  returns JSON `{"summary": ..., "relevance_score": ...}`, relevance an "integer out of 10"; the passages "are
  re-ranked according to the new relevance scores" (lines 709 to 721). RCS "also injects metadata about the source
  paper, like its citation count and journal" (lines 104 to 105).
- Law: the prompt is the rule: "The excerpt may be irrelevant. Do not directly answer the question - only summarize
  relevant information" (lines 711 to 712). Scaling rule as stated: "Since the RCS step is performed in an
  embarrassingly parallel fashion, it's highly efficient, and its utility can be applied to an arbitrarily deep
  ranking, up to the rate or cost limits of the LLM API" (lines 731 to 732).
- Sizes: top-k (`consider_sources`) "set to 30 by default in LitQA experiments ... for our WikiCrow prompts this
  parameter was set to 25" (lines 615 to 617). "a contextual summary will be 200-400 tokens compared with our standard
  document's chunk size of 2,250 tokens" (lines 724 to 725); "no decrease in summarization efficacy ... across
  document chunk sizes from 750-3,000 tokens" (lines 726 to 727). Depth: "a significant increase in accuracy with
  increasing depth ... from 1 to 10 (t(2.15) = 5.44, p = 0.014), and a long tail of diminishing performance gains from
  10 to 30 (the default)"; "having a deep (>10) RCS ranking list, with a high-performing LLM, was crucial" (lines 182
  to 185). No RCS ablation: RCS "significantly increases retrieval accuracy (t(3.92) = 9.29, p < 0.001)" (lines 173
  to 174). Temperature 0 (lines 648 to 649).
- Conditions: the model doing RCS must be strong enough: "smaller models (GPT-3.5-Turbo (RCS), Llama3 (70B)) decrease
  overall accuracy when used for RCS, relative to not using a model at all. This indicated there is a comprehension
  threshold that must be met for effective summarization and relevance evaluation" (lines 175 to 177). This "differs
  from the intuition in prior work, which utilized a cheaper model during the RCS step" (lines 733 to 734). RCS "is
  more costly than retrieval without a contextual summary, [but] allows PaperQA2 to examine much more text per user
  question" (lines 103 to 104).
- Cannot do: none stated beyond the cost and the model threshold above.
- Depends on: P11-2 (chunks and embeddings); feeds P11-4 and P11-6.
- Place: section 2, lines 97 to 105; section 3, lines 169 to 185; section 8.1.1 "Gather Evidence Tool", lines 696 to
  734; Figure 2D caption, lines 146 to 148.

## P11-4. A cut-off on how many ranked summaries enter the answer: recall against distraction (X-069 ai-paperqa2)
- What it is: "the number of contexts or text chunks to include in the final text generation step ... increasing the
  count improves the chance of including the key context needed to answer a question (improving accuracy), but also
  increases the amount of distracting irrelevant context that reduces precision" (lines 152 to 159). Generate Answer
  "answers questions by taking a subset of the top ranked sources (from the RCS ranking), and injects them into a
  final context" (lines 741 to 742).
- Law: the trade-off as stated above; no formula.
- Sizes: `max_sources` "5 in the top-performing Answer cutoff @ 5, but 15 for all other experiments" (lines 611 to
  613); "15 gives highest precision and 5 gives highest accuracy" (lines 160 to 161); "The default in this study was
  to inject 15 contextual summaries, but we saw maximal accuracy with 5 at the cost of precision" (lines 742 to 743).
  Temperature 0 (lines 645 to 646).
- Conditions: none stated beyond the trade-off.
- Cannot do: none stated.
- Depends on: P11-3 (the ranking it cuts).
- Place: section 3, lines 152 to 161; section 8.1, lines 611 to 613; "Generate Answer Tool", lines 739 to 757.

## P11-5. Answers bound to the evidence, with citation keys and a refusal option (X-069 ai-paperqa2)
- What it is: the answer prompt: "If the context provides insufficient information and the question cannot be
  directly answered, reply 'I cannot answer.' For each part of your answer, indicate which sources most support it
  via citation keys ... Only cite from the context and only use the valid keys" (lines 747 to 750); "The context
  comes from a variety of sources and is only a summary, so there may inaccuracies or ambiguities" (lines 751 to 752).
  In the benchmark, "models can refuse to answer via selecting Insufficient information" (line 80). Two measures
  separate refusal from error: "precision, the fraction of questions answered correctly when a response is provided,
  and accuracy, the fraction of correct answers over all questions"; recall is the share "where the system attributed
  its answer to the correct source DOI" (lines 82 to 84).
- Law: precision = correct / answered; accuracy = correct / all (lines 82 to 83, in words).
- Sizes: precision "85.2% ± 1.1% (mean ± SD, n = 3)", accuracy "66.0% ± 1.2%", "insufficient information" chosen in
  "21.9% ± 0.9%" of answers (lines 111 to 113). Humans: precision "73.8% ± 9.6% (mean ± SD, n = 9)", accuracy "67.7% ±
  11.9%" (lines 128 to 129). Grading: "Unsure" when insufficient is chosen, except where the ideal answer is "null",
  then "Correct" (lines 941 to 943).
- Conditions: "some questions are intended to be unanswerable" (lines 80 to 81). The paper ties the low rate of
  reasoning errors to this setting: "This statement is specific to the agentic RAG setting presented here: language
  models like GPT-4 on their own ... would still be expected to hallucinate at high rates" (lines 242 to 243).
- Cannot do: none stated.
- Depends on: P11-3, P11-4.
- Place: section 2, lines 80 to 84, 110 to 131; "Generate Answer Tool", lines 745 to 757; section 8.2.2, lines 941
  to 943.

## P11-6. Citation traversal: widen the search one citation step from the best-scored papers, filtered by overlap (X-069 ai-paperqa2)
- What it is: a tool "to traverse one degree of citations, both forward in time ('future citers') and backwards in
  time ('past references')". "The traversal originates from any paper containing a highly-scored contextual summary"
  (lines 761 to 764). It "exploits the citation graph as a form of hierarchical indexing to add additional relevant
  sources" (lines 107 to 108). Citations from several providers are merged by "a best-effort de-duplication ... using
  casefolded title and lowercased DOI" (lines 801 to 803). Candidates are binned by how many of the source papers
  cite or are cited by them; bins below a threshold are dropped; a cap on papers is applied; within a bin, ties are
  broken by future-citer count (lines 805 to 828).
- Law: Algorithm 1 (lines 830 to 867; symbols from the PDF): `Dprev ← {s_d | s ∈ S ∧ s_score ≥ θscore}`;
  `D ← GETCITATIONS(Dprev, 1fut)`, "|D| = |Dprev|"; `θo ← ⌈α × |D|⌉`; FILTEROVERLAP bins papers "according to
  decreasing overlap", "Highest overlapping citations come first"; `if o < θo ∨ |Dout| ≥ ℓ then break`; papers
  already in Dprev are removed; "If the entire bin won't fit within limit ℓ ... Keep subset with the most future
  citers"; `Dout ← Dout ∪ D`. Stated in prose: "θo = ⌈α × |Dprev|⌉, where α is known as the overlap fraction" (lines
  794 to 796).
- Sizes: score threshold "eight (inclusive)" on the 0 to 10 RCS score (line 764); α "defaulted to 1/3" (lines 795 to
  796, 819 to 821; plain copy shows "31"); "a twelve paper limit ℓ" (line 821); "one API call per provider per
  direction, totalling four API calls/paper" (lines 799 to 800). Worked example: six source DOIs gave "one DOI cited by
  four papers, five DOIs cited by three papers, 29 DOIs cited by two papers, and 428 DOIs cited by just one paper"
  (lines 811 to 813); "with an α = 2/5 and traversing from six source DOIs, all citations not appearing in at least
  three source DOIs were discarded" (lines 815 to 819), and the same example is said to mean "only keeping six of the
  bin of 29 DOIs cited by two papers" under the twelve-paper limit (lines 821 to 822) (the text's two statements of
  the example, copied as they stand). Table 1a, starting-paper count |Dprev| 1 to 10: counts 2147, 941, 530, 386,
  307, 216, 154, 67, 29, 12; per cent 44.8, 19.6, 11.1, 8.1, 6.4, 4.5, 3.2, 1.4, 0.6, 0.3 (lines 768 to 776).
  Table 1b: for |Dprev| = 1 to 7+, overlap 1 holds 100.0, 91.3, 91.7, 90.8, 90.8, 88.7, 87.5 per cent of traversed
  citations; overlap 2 holds 8.7, 7.4, 7.5, 7.2, 8.2, 8.5 (lines 778 to 792; column alignment partly lost in the
  plain copy). Ablation without it: accuracy up "(t(2.55) = 2.14, p = 0.069)", DOI recall "significantly increased
  ... (t(3) = 3.4, p = 0.022) at all stages" (lines 164 to 166).
- Conditions: "All three providers only provide partial paper details, meaning a large fraction of the time a title or
  DOI is not present in the response metadata" (lines 800 to 801). Traversal is only from summaries at or above the
  score threshold (line 764).
- Cannot do: none stated.
- Depends on: P11-3 (the relevance scores it starts from); P11-2 (found papers are then parsed).
- Place: section 2, lines 106 to 108; section 3, lines 163 to 167; "Citation Traversal Tool" and Algorithm 1, lines
  759 to 867.

## P11-7. The agent's working rule and stop condition, given in its prompt with a live status (X-069 ai-paperqa2)
- What it is: the agent is prompted: "Search for papers, gather evidence, collect papers cited in evidence then
  re-gather evidence, and answer. Gathering evidence will do nothing if you have not done a new search or collected
  new papers"; when evidence is short, "Search for more papers (preferred) - Collect papers cited by previous evidence
  (preferred) - Gather more evidence using a different phrase" (lines 656 to 662). The tools are given as "An ordered
  list of tool names" (lines 619 to 621).
- Law: the stop rule: "Once you have five or more pieces of evidence from multiple sources, or you have tried a few
  times, call {gen_answer_tool_name} tool ... you do not need to restate the answer and can simply terminate if the
  answer looks sufficient. The current status of evidence/papers/cost is {status}" (lines 665 to 668).
- Sizes: five pieces of evidence from multiple sources (line 665).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P11-1.
- Place: section 8.1.1, lines 651 to 671.

## P11-8. Structured output of the summariser carries metadata through the pipeline (X-069 ai-paperqa2)
- What it is: "the LLM can be prompted to provide its summary in a structured JSON or XML format to simplify its
  downstream data extraction. In addition to a relevance score used for reranking, this structure can include
  metadata (such as a gene name) which will be retained through the PaperQA workflow. This is used to reduce
  hallucination and confusion in the final answer context" (lines 727 to 731). For WikiCrow, "gene names are also
  prompted to be extracted as additional JOSN keys, these are kept and injected in the final answering context" (lines
  722 to 723); the change was made against "gene name confusion between the RCS step and the generate answer tool"
  (lines 1110 to 1112).
- Law: none stated.
- Sizes: "Among the reasoning issues reported by the evaluators, only 2 / 171 statements had issues with gene name
  confusion" (lines 1113 to 1114).
- Conditions: the evaluation of these features rested on "heuristics" "Due to the complexity and time required to
  evaluate WikiCrow accuracy" (lines 1109 to 1110); gene-name confusion and table misreading were "anecdotally ... the
  two most frequent issues found by the authors while developing WikiCrow" (lines 1112 to 1113).
- Cannot do: none stated.
- Depends on: P11-3.
- Place: "Gather Evidence Tool", lines 721 to 731; section 8.3, lines 991 to 993, 1109 to 1114.

## P11-9. A composed pipeline: several agent queries, one per section, stitched by a script (WikiCrow) (X-069 ai-paperqa2)
- What it is: WikiCrow "generates cited Wikipedia-style articles about human protein-coding genes by combining several
  PaperQA2 calls on topics such as the structure, function, interactions, and clinical significance of the gene"
  (lines 195 to 197). Figure 3A: "the initial seed variable (gene name), PaperQA2 prompts for each section, and
  overview LLM call. Each section feeds into a Python script which stitches the outputs together" (lines 224 to 225).
- Law: none stated.
- Sizes: "a linked set of 5 different queries, 4 to PaperQA2, and 1 to a frontier LLM model, GPT-4-Turbo" (lines 988
  to 989). 240 articles; "1219.0 ± 275.0 words (mean ± SD, N = 240)" against Wikipedia's "889.6 ± 715.3 words"; "491.5 ±
  324.0 seconds" per article; "$4.48 ± $1.02 per article (including costs for search and LLM APIs)" (lines 203 to
  206). Top-k 25 for WikiCrow prompts (line 617); Grobid parsing and section chunking used (lines 627 to 643, 990 to
  992).
- Conditions: articles were generated only for genes with non-stub Wikipedia articles, for matched comparison (lines
  203, 995 to 997).
- Cannot do: none stated.
- Depends on: P11-1 to P11-8, P11-10.
- Place: section 4, lines 193 to 206; Figure 3, lines 224 to 227; section 8.3, lines 988 to 993.

## P11-10. Parsing and chunking choices, with their effect on tokens and on accuracy (X-069 ai-paperqa2)
- What it is: two parsers, `paperqa_default (PyMuPDF)` and `grobid`; two chunkers, `simple_overlap` ("a sliding
  window with overlap") and `sections` ("one chunk per section where possible") (lines 627 to 643). Grobid "reliably
  parses sections, tables, and citations" (line 96). Grobid output is shorter because of "a reduction in excess
  whitespace as well as the removal of reference sections" (lines 1116 to 1118).
- Law: none stated.
- Sizes: "Across a sample of 5,363 papers, PyMuPDF's parsings resulted in an average of 16,040 tokens per paper, while
  Grobid's parsings resulted in an average 8,903 tokens" (lines 1115 to 1116). Overlap 750 characters (line 636).
  "Grobid parsings and larger chunk sizes did not significantly increase precision, accuracy, or recall on LitQA2"
  (lines 187 to 188). No table extraction errors reported in WikiCrow (line 1114).
- Conditions: the null on LitQA2 "is likely specific to being a retrieval task, as there is often only a single
  passage needed from a paper's body"; "better parsings [were] crucial for extracting data from tables in WikiCrow"
  (lines 188 to 191, "Anecdotally").
- Cannot do: none stated.
- Depends on: P11-2.
- Place: section 3, lines 187 to 191; section 8.1, lines 627 to 643; section 8.3, lines 1114 to 1118; Figure 6,
  lines 973 to 975.

## P11-11. Claim extraction cut by section, with a second model filtering the claims by score (ContraCrow, step 1) (X-069 ai-paperqa2)
- What it is: "the provided paper is split into chunks. To maintain context for extracting claims, each chunk is only
  split within its respective section ... and the section and paper titles are included. Each resulting chunk is
  then fed into a claim-extraction LLM to extract claims candidates. The resulting extracted claims are each
  evaluated by a filtering LLM that assesses the claims based on quality and generalizability, assigning a score out
  of 10" (lines 1125 to 1130).
- Law: "Only claims scoring 8 or higher are considered" (line 1130).
- Sizes: chunks "up to 5000 characters (no overlap)" (line 1127); "35.16 ± 21.72 (mean ± SD, N = 93) claims per
  paper"; "3,180 claims analyzed over the 93 papers" (lines 282 to 283); 100 papers drawn, "7 of these papers failed
  to parse, leaving our dataset at 93" (lines 1158 to 1159); "gpt-4-turbo-2024-04-09 was used for both LLM models in
  the claim-generation step" (line 1160).
- Conditions: step 1 runs "Unless provided" claims (line 1125).
- Cannot do: none stated.
- Depends on: none within this text beyond parsing (P11-10).
- Place: section 5, lines 260 to 261; section 8.4, lines 1125 to 1130; section 8.4.2, lines 1158 to 1161.

## P11-12. Each claim checked independently against the whole literature, as a batch of independent agent runs (ContraCrow, step 2) (X-069 ai-paperqa2)
- What it is: "each claim is fed into PaperQA2 with a special contradiction detection prompt ... The system considers
  each claim independently and identifies relevant papers across literature" (lines 1132 to 1135). The paper frames
  the scale: contradiction detection "is a 'one versus many' problem ... At scale, contradiction detection becomes a
  'many versus many' problem and loses feasibility for humans" (lines 249 to 251); PaperQA2 "can explore scientific
  literature at much higher throughput than human scientists" (line 247).
- Law: none stated.
- Sizes: claims "fed into the contradiction-detection step ... in batches of 1,000 claims" (lines 1160 to 1161);
  "Claude 3.5 Sonnet ... a chunk size of 7000 characters, a temperature of 0, and a simple overlap of 250" (lines 1138
  to 1139); experts were given "the top 15 paper chunks identified as relevant to the claim by PaperQA2 (the same
  chunks ContraCrow had access to)" (lines 325 to 326); the model response references "up to 10 'evidence chunks'"
  (lines 1336 to 1337). Results: "6.85% were deemed ... contradicted, with 2.89%, 3.77%, and 0.19% assigned scores 8,
  9, and 10"; "2.34 ± 1.99 contradictions per paper (mean ± SD)" at threshold 8 (lines 284 to 286).
- Conditions: "just because a claim is detected as a contradiction does not mean that the claim is wrong ... claims can
  contradict but still be contextually valid" (lines 341 to 346).
- Cannot do: none stated beyond the condition above.
- Depends on: P11-1 to P11-6, P11-11, P11-13.
- Place: section 5, lines 245 to 291; section 8.4, lines 1132 to 1139; section 8.4.2, lines 1158 to 1161.

## P11-13. A graded verdict on an 11-point scale, mapped to integers, with a tunable decision threshold (X-069 ai-paperqa2)
- What it is: the system outputs "both an answer and a choice from an 11-point Likert scale ... Utilizing a Likert
  Scale allows the system to give more reliable and interpretable scores when providing rank" (lines 262 to 264). "We
  map the natural language score to integers (0-10) in our calculations, which allows us to tune the decision
  threshold" (lines 1136 to 1137). The scale runs from Explicit Agreement through "Lack of Evidence" to Explicit
  Contradiction (lines 1272 to 1282); "lack of evidence (5)" (line 279).
- Law: positive case = score ≥ 8: "Unless otherwise specified, we use a decision boundary of 8" (line 1139);
  "ContraCrow scores of >= 8 were considered the positive case in order to compare to humans' binary outputs" (lines
  1186 to 1187).
- Sizes: on ContraDetect, "an ROC curve with an AUC of 0.842"; at threshold 8, "73% accuracy, 88% precision, and a
  false positive rate of only 7%" (lines 274 to 276). On 42 hand-made "no-evidence statements", "correctly chose lack
  of evidence (5) as its response 98% of the time" (lines 277 to 280). Experts agreed with 70% of claims scored 8 and
  70% of claims scored 9 or 10: "claims scored as 8 by ContraCrow were not more likely to elicit human agreement (70%)
  than claims scored as 9 or 10 (70%)" (lines 296 to 298).
- Conditions: the paper speculates "overconfidence on ContraCrow's part is the primary driver of its lack of agreement
  with human annotators" (lines 336 to 338).
- Cannot do: the higher scores did not carry higher agreement (lines 296 to 298, as above).
- Depends on: P11-12.
- Place: section 5, lines 262 to 299, 336 to 338; Figure 4, lines 308 to 317; section 8.4, lines 1135 to 1139;
  lines 1186 to 1188.

## P11-14. A benchmark built so that the answer can be checked by source identity, and filtered against shortcuts (X-069 ai-paperqa2)
- What it is: LitQA2 "questions are designed to have answers that appear in the main body of a paper, but not in the
  abstract, and ideally appear only once in the set of all scientific literature. These constraints enable us to
  evaluate response accuracy by matching the system's cited source DOI with the DOI originally assigned" (lines 69 to
  72). "we generated large numbers of questions about obscure intermediate findings from very recent papers, and then
  excluded any questions where either an existing AI system or a human annotator could answer the question using an
  alternative source" (lines 72 to 74). Drafts were tested against ChatGPT 3.5 or 4 and searched in Google Scholar
  "to ensure that it was not trivial to find the exact statement" (lines 880 to 884).
- Law: none stated beyond the construction rules.
- Sizes: 248 multiple-choice questions (line 68); built from LitQA (47) in two stages, "first 100 questions (147), then
  an additional 101 questions" (lines 897 to 899); recent papers "published within the last 36 months" (line 876).
- Conditions: the questions were "generated entirely by experts" (line 75).
- Cannot do: a leak spoiled part of the human comparison: questions "available on GitHub had been parsed by
  google-indexed data aggregators, causing it to trivially return results with a Google search from evaluators";
  outlier human scores ">90%" against an earlier "66.3%"; those answers were excluded; "this did not impact PaperQA2
  performance, because PaperQA2 does not use Google websearch" (lines 921 to 928).
- Depends on: none.
- Place: section 2, lines 68 to 84; section 8.2.1, lines 873 to 899, 921 to 928.

## P11-15. A held-out tranche written after the engineering changes, to check for overfitting to the benchmark (X-069 ai-paperqa2)
- What it is: "To ensure that we did not overfit PaperQA2 to achieve high performance on LitQA2, we generated a new set
  of 101 LitQA2 questions after making most of the engineering changes to PaperQA2" (lines 119 to 120); accuracy on
  the original 147 "did not differ significantly" from the new 101 (lines 120 to 122, 945 to 948).
- Law: none stated.
- Sizes: Table 2 (lines 960 to 968), accuracy old 147 / new 101, precision old 147 / new 101: Claude-3-Opus 59.0% ±2.4%
  / 54.5% ±6.1%, 93.9% ±3.7% / 82.6% ±6.0%; Gemini-1.5-Pro 55.8% ±5.7% / 59.4% ±2.3%, 93.2% ±1.8% / 83.0% ±4.6%;
  GPT-4-Turbo 64.4% ±1.8% / 63.7% ±7.4%, 91.3% ±2.1% / 81.8% ±7.3% ("all errors shown are CI intervals").
- Conditions: "after making most of the engineering changes" (line 120), not all.
- Cannot do: none stated.
- Depends on: P11-14.
- Place: section 2, lines 119 to 122; section 8.2.2, lines 945 to 948; Table 2, lines 960 to 968.

## P11-16. Repeated runs at temperature 0 and an extraction model for grading (X-069 ai-paperqa2)
- What it is: "LitQA answer order was randomized for each call, and, for all configurations shown, 3 full runs of all
  LitQA questions were performed. 3 runs were necessary to control for the inherent noise in LLM inference, even at 0
  temperature" (lines 932 to 935). Grading used "an evaluation LLM call (GPT-4-0613), which extracted the letter
  answer from PaperQA2's output" (lines 935 to 936), then "parsed and graded against the LitQA2 benchmarks correct
  ideal answer" (line 941).
- Law: none stated.
- Sizes: 3 runs per configuration (line 933); temperature 0 (lines 645 to 649, 934). Baselines: the earlier PaperQA
  configuration (smaller RCS model, smaller ranking depth, no citation traversal, no Grobid) scored accuracy 36.7% and
  precision 76.5% (lines 978 to 981). Elicit "Answers resulted in > 90 % 'unsure' answers" on the last 101 questions
  (line 977).
- Conditions: other systems were run by hand through their web interfaces, answers "manually interpreted" where
  needed (lines 950 to 954).
- Cannot do: none stated.
- Depends on: P11-14.
- Place: section 8.2.2, lines 930 to 981.

## P11-17. Human graders blinded to origin, with a contiguous-order rule and an overlap sample for agreement (X-069 ai-paperqa2)
- What it is: WikiCrow and Wikipedia statements were matched by gene, stripped of HTML and citations, and "All
  references were replaced with random numbers between 1 and 30 ... reformatted as [x], to hide their origin" (lines
  1008 to 1011); "shuffled for each of the 4 evaluators", each graded 200 "while blinded to the statement origins"
  (lines 1013 to 1014). Graders judged "Is it cited?" and "Is the information correct, as cited?", with any failing
  sentence counting "against the entire statement" (lines 1029 to 1038). "any statements that were not graded in a
  contiguous block from the initial statement were excluded from analysis (to avoid biasing towards simple
  statements)" (lines 1097 to 1098). Errors were then classed as reasoning, attribution or trivial (lines 229 to 233).
- Law: precision for WikiCrow = "cited and supported statements over all cited statements" (line 214).
- Sizes: 375 statements graded (lines 207, 1096); "40 statements overlapped between 2 or more evaluators. Among those
  40, 77.5% (31) had agreement, and 22.5% (9) had a disagreement" (lines 1099 to 1100). Results: "cited and
  unsupported" 13.5% against 24.9% (p = 0.0075); uncited 3.5% against 13.6%; precision 86.1% against 71.2% (lines 211
  to 216); reasoning errors 12 against 26, attribution errors 10 against 16 (lines 234 to 235). Pay $10 per statement
  plus $10 bonus beyond 50 by a deadline of about five days (lines 1092 to 1094). Sampling: 19,255 protein-coding
  genes, 3,639 with non-stub articles, 300 sampled, 500 Wikipedia statements from paragraphs over 25 characters, 240
  unique genes (lines 995 to 999).
- Conditions: an earlier study by the same group reported lower unsupported rates; it differed in sampling, in
  single-sentence statements, and in lacking "blinded external evaluators" (lines 1102 to 1107).
- Cannot do: none stated.
- Depends on: P11-9.
- Place: section 4, lines 203 to 237; section 8.3, lines 995 to 1107.

## P11-18. Two human checks of the contradiction finder: validation with the model's reasoning, detection without it (X-069 ai-paperqa2)
- What it is: in "contradiction validation" experts saw the claim, its source chunk, "ContraCrow's reasoning, and all
  chunks cited in the reasoning" and gave binary agreement (lines 1163 to 1171). Because "annotators ... might exhibit
  some bias toward agreeing with the model or otherwise be influenced by the model's reasoning and chosen sources",
  a "contradiction detection" task was added "without any access to ContraCrow's reasoning", with the same up to 15
  chunks the model had (lines 318 to 327, 1173 to 1181). The paper notes detection "is a much more challenging task
  for annotators than the contradiction validation task" (lines 321 to 324).
- Law: none stated.
- Sizes: validation: 100 claims (scores 8: 50, 9: 48, 10: 2) over 5 evaluators, no overlap (lines 1163 to 1165);
  "Annotators agreed with ContraCrow's findings on 70% of evaluated claims, or 1.64 contradictions per paper ... (p =
  1e-4 ...), with an F1 score of 0.82" (lines 295 to 296). Detection: 30 claims (scores 0 to 4: 10, 8: 10, 9 or more:
  10) over 5 evaluators, each claim by at least 2 (lines 1173 to 1175); experts agree with each other on "75.5% ±
  13.43%" (N = 10 pairwise comparisons) and with ContraCrow on "60.42% ± 5.99%" (N = 5), p = 0.015 (lines 328 to 335);
  mean standard deviation per claim 1.45 (N = 30) and mean Pearson correlation between evaluators 0.579 ± 0.197 (N =
  5) (lines 315 to 317). Pay $12 and $20 per claim, $200 completion bonus at about one week (lines 1190 to 1193).
- Conditions: evaluators were told to decide only from the provided chunks and claim, not from outside text (lines
  1167 to 1171, 1180 to 1181, 1295 to 1298); "1.64 validated contradictions per paper, serves as a lower bound"
  (lines 298 to 299).
- Cannot do: none stated beyond the bias it was built to expose.
- Depends on: P11-12, P11-13.
- Place: section 5, lines 293 to 346; Figure 4, lines 308 to 317; section 8.4.2, lines 1156 to 1193; instructions,
  lines 1195 to 1390.

## P11-19. A test set derived from the benchmark by flipping answers, plus a hand-made set with no evidence (ContraDetect) (X-069 ai-paperqa2)
- What it is: "we converted half of the question-answer pairs in LitQA2 into declarative, incorrect statements that
  are contradicted by the papers referenced ... We converted the other half ... into declarative, correct statements"
  (lines 267 to 271). Questions with "null" answers were removed; the conversion was done by gpt-4-turbo; "Each
  question corresponds to exactly 1 statement" (lines 1143 to 1148). 42 "no-evidence statements" were written by hand
  with "extensive literature review to ensure that no literature has reported on the claim"; "Any claims with found
  evidences were removed" (lines 1150 to 1154).
- Law: none stated.
- Sizes: 42 no-evidence statements (line 1150); results as in P11-13.
- Conditions: no overlap between the no-evidence set and LitQA2 (lines 1151 to 1152).
- Cannot do: none stated.
- Depends on: P11-14.
- Place: section 5, lines 266 to 280; section 8.4.1, lines 1141 to 1154.

Also held, not a mechanism of its own: the production runs used "a more featureful HTTP server" with "MongoDB request
caching, Redis object caching and global-load balancing, several PostgreSQL DBs ..., cost-monitoring modules,
time-profiling modules, configuration storage and run orchestration (Dagster and kubernetes)"; "None of these features
affect performance on a per-query basis, but provide increased scalability, measurability, and persistence" (lines 565
to 574). Ablations are "nested configuration objects" and "All experiments performed in this work correspond to included
configuration objects" (lines 587 to 588). Human LitQA2 incentives and calibration of question writers ("the first 10 or
so questions ... carefully reviewed", hourly $50, then per accepted question) are at lines 886 to 919.

---
