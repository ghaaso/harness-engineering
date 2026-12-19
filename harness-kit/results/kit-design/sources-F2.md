# sources-F2: open pre-trained models that map a text to places in a repository (finder F2)

Status: fetch list written before fetching (sizes from HEAD requests). Text only; no weights, datasets or code.
Local folder: C:\Users\User\Documents\projects\research-runs\kit-design-2026-12-01\F2\ (papers/ = pdftotext -layout text, cards/ = raw model-card README, api/ = HF metadata JSON).
Note: the disk had 5.5 MB free, so each PDF was streamed through pdftotext and the PDF itself was not kept (bytes transferred are as listed).

## Planned fetches (arXiv PDF bytes)
P01 2505.07849 2131883 | P02 2512.20482 1627185 | P03 2412.01007 953367 | P04 2503.09089 846547 | P05 2603.17829 1690747
P06 2608.29831 953636 | P07 2505.24715 3573866 | P08 2411.12644 630429 | P09 2508.21290 287613 | P10 2506.05176 782526
P11 2512.21332 361801 | P12 2505.16901 1900950 | P13 2501.05040 3614206 | P14 2503.22424 1029896 | P15 2502.00350 823858
P16 2512.22469 1375465 | P17 2501.18005 523032 | P18 2411.19099 1615847 | P19 2606.11864 736400 | P20 2610.33958 344774
P21 2203.03850 721626 | P22 2510.22530 869782
Total papers 26,193,000 bytes; model cards and metadata about 0.3 MB. Left out for the cap: RepoGraph (6.7 MB).


## Fetched (2026-12-01, after the disk was freed)
22 paper texts in papers/ (pdftotext -layout, PDFs not kept; sizes as in the plan, 26.2 MB transferred). 24 model cards in cards/ and 24 metadata files in api/ (CodeScout 1.7B/4B/14B, C2LLM 0.5B/7B, CodeFuse-CGM-72B added). The three CodeScout cards are the empty auto-generated template (identical, no licence, no paper link, no base model in metadata); take licence and recipe from the paper (papers/2603.17829.txt). Paper texts: UniXcoder 2203.03850; CodeXEmbed 2411.12644; co-change LtR 2411.19099; CoRNStack 2412.01007; SWE-Fixer 2501.05040; stack-trace fine-tune 2501.18005; OrcaLoca 2502.00350; LocAgent 2503.09089; CoSIL 2503.22424; SweRank 2505.07849; CGM 2505.16901; CoRet 2505.24715; Qwen3 Embedding 2506.05176; jina-code-embeddings 2508.21290; AutoCrashFL 2510.22530; SweRank+ 2512.20482; C2LLM 2512.21332; GraphLocator 2512.22469; CodeScout 2603.17829; CORE-Bench 2606.11864; A2Agent 2608.29831; small-agent structural-tools study 2610.33958.

## Candidates (license and size from the metadata JSON, task from the paper abstract)
Task key: (a) issue text to files/functions; (b) error or stack trace to file; (c) a change to co-changing files.
Weights column: yes = on the Hub with the licence shown.

| Model | Size | Licence | Task / how it maps | Weights | Paper text | Can do / cannot do (from the source) |
|---|---|---|---|---|---|---|
| SweRankEmbed-Small / -Large | see api/ | cc-by-nc-4.0 | (a) retriever over functions of one repository, issue as query | yes | 2505.07849 | Source: traditional rankers "struggle with the verbose and failure-descriptive nature of issue localization queries"; trained on SWELOC (issue to modified code). Non-commercial licence. |
| SweRankLLM-Small / -Large | see api/ | cc-by-nc-4.0 | (a) listwise reranker over the retriever's top list | yes | 2505.07849 | Second pass over candidates; needs the retriever first. Non-commercial. |
| SweRankMulti and SweRankAgent (SweRank+) | not confirmed | not confirmed | (a) multilingual ranker plus multi-turn search | not confirmed (no card found) | 2512.20482 | Multilingual; agent loop adds iteration cost. |
| CodeRankEmbed / CodeRankLLM (CoRNStack) | see api/ | MIT | (a) query-to-code retrieval and listwise rerank; not issue-specific | yes | 2412.01007 | General query-to-code; no repository structure. |
| nomic-embed-code | see api/ | Apache-2.0 | (a) code embedding, query-to-code | yes | card only | Same limit. |
| jina-code-embeddings 0.5b / 1.5b | 0.5b / 1.5b | cc-by-nc-4.0 | (a) code embeddings from a generation model | yes | 2508.21290 | Non-commercial. |
| SFR-Embedding-Code 400M / 2B (CodeXEmbed) | 0.4B / 2B | cc-by-nc-4.0 | (a) multi-task code retrieval incl. text-to-code, code-to-code | yes | 2411.12644 | Non-commercial. |
| bge-code-v1 | see api/ | Apache-2.0 | (a) code embedding | yes | card only | General query-to-code. |
| Qwen3-Embedding-0.6B, Qwen3-Reranker-0.6B | 0.6B | Apache-2.0 | (a) general text and code embed and rerank | yes | 2506.05176 | Not issue-trained; baseline for a general model. |
| C2LLM-0.5B / 7B | 0.50B / 7.67B | Apache-2.0 | (a) code retrieval with adaptive cross-attention pooling | yes | 2512.21332 | General code retrieval. |
| UniXcoder | base | Apache-2.0 | encoder for code-to-code and text-to-code | yes | 2203.03850 | CoRet (2505.24715) says such models "miss repository-level structures". |
| CoRet | not confirmed | not confirmed | (a) dense retriever with repository hierarchy and call-graph terms in the loss | not confirmed | 2505.24715 | The only retriever here that trains on repository structure; weights not found. |
| LocAgent Qwen2.5-Coder-7B-CL / 32B-CL | 7B / 32B | 7B: MIT tag, "verify"; 32B: none shown | (a) agent that searches a code graph with tool calls; a model plus a harness | yes | 2503.09089 | Needs its graph and tool loop; not a single lookup. |
| CodeScout 1.7B / 4B / 14B | 1.72B / 4.02B / 14.77B | not shown on card | (a) RL-trained code-search agent | yes (card empty) | 2603.17829 | Agent loop; recipe in the paper. |
| SWE-Fixer-Retriever-7B | 7B | MIT | (a) BM25 candidates then file retrieval | yes | 2501.05040 | Two-stage with BM25 first. |
| CodeFuse-CGM-72B | 72.7B | Apache-2.0 | (a) graph-integrated LLM over a repository graph | yes | 2505.16901 | Too large for a 12 GB card without quantisation; the paper's graph must be built. |
| Stack-trace fine-tune (SAP) | n/a | none | (b) stack trace to faulty code element | not found | 2501.18005 | Trained on one company's code (mutation-made traces). AutoCrashFL 2510.22530 is an agent for the same job; weights not found. |
| Co-change LtR (Random Forest) | n/a | none | (c) PR-level co-changed methods from code features plus history | no model; replication repo only | 2411.19099 | Retrain "bi-monthly": accuracy declines after 60 days. Java only (150 projects). |
| OrcaLoca, CoSIL, GraphLocator, A2Agent | n/a | n/a | (a) agent frameworks over a code graph | frameworks, not pre-trained models | 2502.00350, 2503.22424, 2512.22469, 2608.29831 | Cost is the loop; they need an LLM behind them. |

## What the studies say a retriever cannot do
- CORE-Bench (2606.11864): the abstract says a coding agent must "navigate a concrete repository state, locate relevant files and functions, gather supporting context, and filter similar in-repository distractors"; models strong on standard code search "are often less useful for this search process". Text says some added components "fail to improve retrieval and can even reduce" it; Level-2 results "still does not fully solve" cross-file distractors.
- Small-agent study (2610.33958): "the embedding index, not the code graph, carries the gain"; the gain is "mostly exposure"; tool output harms two small models; a 4B model with tools does not match a 32B model without them (pre-registered claim failed). Nine Qwen3 and Gemma 4 models, SWE-bench only.

## Gaps
(b) error or stack trace to file: no open pre-trained model found. (c) change to co-changing files: no open model found; one learning-to-rank method on Java. SweRank+, CoRet and the stack-trace weights not found. Every issue-trained model here was trained on SWE-style Python issue data; none was shown on a repository outside that distribution except in their own papers (not checked here). Paper figures were not tabulated by rule.

DONE
