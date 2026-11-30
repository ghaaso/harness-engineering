# Library facts (collected 2026-11-30)

Sources: PyPI JSON API (`https://pypi.org/pypi/<name>/json`), each project's own repository files (raw GitHub) and documentation. Only reads; nothing installed. Version = latest on PyPI at collection; date = upload time of its first file (UTC). "Windows wheel" = a `win_*` tagged file in that release's file list; a pure-Python `py3-none-any` wheel runs on Windows without a platform tag. "not stated" = the sources read were silent.

## 1. tree-sitter, tree-sitter (PyPI), tree-sitter-language-pack
- tree-sitter core: LICENSE file begins "The MIT License (MIT) ... Copyright (c) 2018 Max Brunsfeld". https://raw.githubusercontent.com/tree-sitter/tree-sitter/master/LICENSE
- `tree-sitter` (Python binding): 0.27.0, 2026-11-23, PyPI classifier "License :: OSI Approved :: MIT License"; Windows wheels: yes (`tree_sitter-0.27.0-cp311-cp311-win_amd64.whl`, also cp312 and win_arm64). Source https://github.com/tree-sitter/py-tree-sitter
- `tree-sitter-language-pack`: 1.28.0, 2026-11-26, PyPI license expression "MIT"; Windows wheel: yes (`...-cp311-abi3-win_amd64.whl`, win_arm64). PyPI summary: "Pre-compiled tree-sitter grammars for 371 programming languages". README: "Parse and understand source code in 371 languages ... with one dependency and no grammars to compile." and "downloads each parser on first use so the install stays small"; "Pre-compiled parsers at ABI 14 (backwards compatible with tree-sitter 0.21-0.26)"; "All included tree-sitter grammars are permissively licensed (MIT, Apache-2.0, BSD, ISC, or similar)". https://github.com/xberg-io/tree-sitter-language-pack
- Incremental and error tolerant, README quote: "Tree-sitter is a parser generator tool and an incremental parsing library. It can build a concrete syntax tree for a source file and efficiently update the syntax tree as the source file is edited." and "**Robust** enough to provide useful results even in the presence of syntax errors". https://raw.githubusercontent.com/tree-sitter/tree-sitter/master/README.md
- Tags queries, code-navigation doc: "_Tagging_ is the act of identifying the entities that can be named in a program. We use Tree-sitter queries to find those entities." "The essence of a given tag lies in two pieces of data: the _role_ of the entity that is matched (i.e. whether it is a definition or a reference) and the _kind_ of that entity ... Our convention is to use a syntax capture following the `@role.kind` capture name format, and another inner capture, always called `@name`". Vocabulary table: `@definition.class`, `@definition.function`, `@definition.interface`, `@definition.method`, `@definition.module`, `@reference.call`, `@reference.class`, `@reference.implementation`. "It is expected that tag queries for a given language are located at `queries/tags.scm` in that language's repository." https://raw.githubusercontent.com/tree-sitter/tree-sitter/master/docs/src/4-code-navigation.md

## 2. bm25s
- 0.3.17, 2026-11-27; PyPI classifier MIT License; wheel `bm25s-0.3.17-py3-none-any.whl` (pure Python, no win tag). https://github.com/xhluca/bm25s
- README: "BM25S (or BM25-Sparse) is an ultrafast implementation of BM25 in pure Python, powered by Numpy"; "`bm25s` is implemented in pure Python and leverage sparse matrices to store eagerly computed scores for all document tokens."; "There is no dependencies on Java or Pytorch - all you need is Numpy, and optional lightweight dependencies for stemming and speedup via `numba`".
- Variants (README "Variants"): `method="robertson"` ("we set `idf>=0` to avoid negatives"), `"atire"`, `"bm25l"`, `"bm25+"`, `"lucene"`; "By default, `bm25s` uses `method="lucene"`". BM25+/BM25L take `delta` (default 0.5).
- Own tokenizer: yes. `bm25s.tokenize(corpus, stopwords="en", stemmer=stemmer)` and a `Tokenizer` class ("customize the tokenization process", args stemmer, stopwords, splitter); stemming optional via PyStemmer.
- Index on disk (from `BM25.save` in source, defaults): `data.csc.index.npy`, `indices.csc.index.npy`, `indptr.csc.index.npy` (sparse CSC matrix as NumPy files), `vocab.index.json`, `params.index.json`, `nonoccurrence_array.index.npy`, optional `corpus.jsonl`. README: load with `mmap=True` as a memory-mapped file. Source https://raw.githubusercontent.com/xhluca/bm25s/main/bm25s/__init__.py
- Incremental add/delete: not stated in what was read (scores are "eagerly computed").

## 3. tantivy (Rust) and tantivy (PyPI)
- Rust tantivy LICENSE: MIT text, "Copyright (c) 2018 by the project authors". README badge "License: MIT". https://github.com/quickwit-oss/tantivy
- README feature list: "BM25 scoring (the same as Lucene)", "Incremental indexing", "LogMergePolicy with deletes". FAQ: "Does tantivy support incremental indexing? - Yes." and "How can I edit documents? - Data in tantivy is immutable. To edit a document, the document needs to be deleted and reindexed." https://raw.githubusercontent.com/quickwit-oss/tantivy/main/README.md
- Python binding `tantivy`: 0.27.0, 2026-10-22, PyPI license expression "MIT", summary "Official Python bindings for the Tantivy search engine"; Windows wheel: yes (`tantivy-0.27.0-cp311-abi3-win_amd64.whl`). https://github.com/quickwit-oss/tantivy-py
- Rust crate version/date not read (PyPI binding only).

## 4. SQLite FTS5
- Docs: "The built-in auxiliary function bm25() returns a real value indicating how well the current row matches the full-text query. The better the match, the numerically smaller the value returned." Example `SELECT * FROM ft WHERE ft MATCH ? ORDER BY bm25(ft)`. https://sqlite.org/fts5.html (section 5.1.1)
- Public domain: copyright page heading "SQLite Is Public Domain". https://sqlite.org/copyright.html
- Version/date, wheel: not collected (part of SQLite).

## 5. faiss-cpu / FAISS
- Licence: repository LICENSE "MIT License, Copyright (c) Facebook, Inc. and its affiliates"; PyPI faiss-cpu license expression MIT. https://github.com/facebookresearch/faiss
- `faiss-cpu` 1.16.0, 2026-11-10; Windows wheels: yes (`faiss_cpu-1.16.0-cp311-cp311-win_amd64.whl`, cp310, win_arm64).
- IndexFlatIP, wiki index table: "Exact Search for Inner Product | `IndexFlatIP` | `"Flat"` | ... | also for cosine (normalize vectors beforehand)"; same table "Exact Search for L2 | `IndexFlatL2` ... brute-force". https://raw.githubusercontent.com/wiki/facebookresearch/faiss/Faiss-indexes.md Header file: `struct IndexFlatIP : IndexFlat` constructed with `METRIC_INNER_PRODUCT` (faiss/IndexFlat.h).
- GPU, INSTALL.md: "The CPU-only faiss-cpu conda package is currently available on Linux (x86-64 and aarch64), OSX (arm64 only), and Windows (x86-64)"; "faiss-gpu, containing both CPU and GPU indices, is available on Linux (x86-64 only) for CUDA 11.4 and 12.1"; "faiss-gpu-cuvs ... is available on Linux (x86-64 only) for CUDA 13.2". PyPI `faiss-gpu` 1.16.0 lists only `faiss_gpu-1.16.0-cp310-abi3-manylinux_2_27_x86_64...whl`. So official GPU wheels for Windows: no (not listed). https://raw.githubusercontent.com/facebookresearch/faiss/main/INSTALL.md

## 6. lightgbm
- 4.7.0, 2026-07-18; LICENSE file "The MIT License (MIT), Copyright (c) Microsoft Corporation" (PyPI metadata gives no licence field); Windows wheel: yes (`lightgbm-4.7.0-py3-none-win_amd64.whl`). Repo now https://github.com/lightgbm-org/LightGBM
- Parameters doc: "`lambdarank`, lambdarank objective. `label_gain` can be used to set the gain (weight) of `int` label and all values in `label` must be smaller than number of elements in `label_gain`"; "`rank_xendcg`, XE_NDCG_MART ranking objective function, aliases: `xendcg`, `xe_ndcg`, `xe_ndcg_mart`, `xendcg_mart`"; "`rank_xendcg` is faster than and achieves the similar performance as `lambdarank`". https://raw.githubusercontent.com/lightgbm-org/LightGBM/master/docs/Parameters.rst
- Query parameter: `group_column` (aliases `group`, `group_id`, `query_column`, `query`, `query_id`): "used to specify the query/group id column"; "**Note**: data should be grouped by query_id".
- `LGBMRanker` docstring (sklearn.py): "LightGBM ranker." with warning "scikit-learn doesn't support ranking applications yet, therefore this class is not really compatible with the sklearn ecosystem." Its `fit` takes `group`; the docs for the group argument: "group : numpy 1-D array. Group/query data. Only used in the learning-to-rank task. sum(group) = n_samples."

## 7. sentence-transformers
- 6.3.0, 2026-11-11; PyPI license expression Apache-2.0 (LICENSE file is Apache 2.0); pure Python wheel. https://github.com/huggingface/sentence-transformers
- MultipleNegativesRankingLoss docs: "*MultipleNegativesRankingLoss* is a great loss function if you only have positive pairs, for example, only pairs of similar texts like pairs of paraphrases, pairs of duplicate questions, pairs of (query, response), or pairs of (source_language, target_language)." Source docstring: "the correct pair (query, positive) should have the highest similarity compared to all in-batch alternatives"; "also known as the InfoNCE loss, SimCSE loss, cross-entropy loss with in-batch negatives". https://raw.githubusercontent.com/huggingface/sentence-transformers/main/docs/package_reference/sentence_transformer/losses.md
- CachedMultipleNegativesRankingLoss docstring: "Boosted version of MultipleNegativesRankingLoss by GradCache"; "Contrastive learning ... with in-batch negatives is usually hard to work with large batch sizes due to (GPU) memory limitation."; "GradCache ... achieves the goal by dividing the computation into two stages of embedding and loss calculation, which both can be scaled by mini-batches. As a result, memory of constant size (e.g. that works with batch size = 32) can now process much larger batches (e.g. 65536)."; "One drawback is about the speed. Gradient caching will sacrifice ..." (sentence_transformer/losses/cached_multiple_negatives_ranking.py).
- CrossEncoder losses in `sentence_transformers/cross_encoder/losses/__init__.py`: ADRMSELoss, BinaryCrossEntropyLoss, CrossEntropyLoss, MultipleNegativesRankingLoss, CachedMultipleNegativesRankingLoss, MarginMSELoss, MSELoss, LambdaLoss (schemes NoWeighting, NDCGLoss1, NDCGLoss2, NDCGLoss2PP, LambdaRank), ListMLELoss, ListNetLoss, PListMLELoss, RankNetLoss. Quotes: ListNet "implements the ListNet ranking algorithm which uses a list-wise approach to learn ranking models. It minimizes the cross entropy between the predicted ranking distribution and the ground truth ranking distribution."; ListMLE "a list-wise approach based on maximum likelihood estimation of permutations"; LambdaLoss "The LambdaLoss Framework for Ranking Metric Optimization ... provides various weighting schemes including LambdaRank and NDCG variations"; MarginMSE "This loss is often used to distill a cross-encoder model from a teacher cross-encoder model or gold labels."; RankNet "learns a ranking function by optimizing pairwise document comparisons".

## 8. transformers, torch
- transformers 5.24.1, 2026-11-24; PyPI license field "Apache 2.0 License"; pure Python wheel.
- torch 2.15.0, 2026-10-28; PyPI license expression "Apache-2.0 AND Apache-2.0 WITH LLVM-exception AND BSD-2-Clause AND BSD-3-Clause AND BSL-1.0 AND ISC AND MIT AND Zlib"; PyPI Windows wheels listed (`torch-2.15.0-cp311/cp312/cp313-...-win_amd64.whl`, 7 win files).
- CUDA on Windows, get-started page (https://pytorch.org/get-started/locally/) embedded install table: `stable,pip,windows,cuda.x` = "pip3 install torch torchvision --index-url https://download.pytorch.org/whl/cu132"; `cuda.y` = ".../whl/cu134". Yes, CUDA wheels for Windows are listed. (The page's static text also names "Windows" and "CUDA 11.8 / 12.6 / 12.8", an older list; the live table is cu132/cu134.)

## 9. onnxruntime-gpu
- 1.32.0, 2026-11-13; PyPI license "MIT License" (classifier MIT); Windows wheels: yes (`onnxruntime_gpu-1.32.0-cp311/cp312/cp313-...-win_amd64.whl`). https://onnxruntime.ai

## 10. text-embeddings-inference (Hugging Face)
- Licence: Apache 2.0 (LICENSE file "Apache License Version 2.0"; GitHub API spdx_id Apache-2.0). Latest GitHub release v1.10.0, 2026-11-25. https://github.com/huggingface/text-embeddings-inference
- Rerankers, README: "Text Embeddings Inference currently supports CamemBERT, and XLM-RoBERTa Sequence Classification models with absolute positions." Table rows Re-Ranking: XLM-RoBERTa (BAAI/bge-reranker-large, bge-reranker-base), GTE (Alibaba-NLP/gte-multilingual-reranker-base), ModernBert (Alibaba-NLP/gte-reranker-modernbert-base). "Re-rankers models are Sequence Classification cross-encoders models with a single class that scores the similarity"; endpoint `/rerank`; "v0.4.0 added support for CamemBERT, RoBERTa, XLM-RoBERTa, and GTE Sequence Classification models".
- Windows: not stated (README has no "Windows" mention; it names Linux, Apple Silicon/Metal, Docker, cargo install).

## 11. mcp (Python SDK)
- 2.3.0, 2026-10-02; LICENSE "MIT License, Copyright (c) 2024 Anthropic, PBC"; pure Python wheel. https://github.com/modelcontextprotocol/python-sdk
- README (main, 2.x): "Speak every standard transport: stdio, Streamable HTTP, and SSE". Run: `uv run mcp run server.py --transport streamable-http`. "Python 3.11+".
- Quick server class: in the 2.x README it is `from mcp.server import MCPServer` / `mcp = MCPServer("Demo")`, not FastMCP. docs/migration.md: "`FastMCP` renamed to `MCPServer`" (error otherwise "No module named 'mcp.server.fastmcp'") and heading "MCPServer (formerly FastMCP)". The v1.x branch README quickstart says "FastMCP quickstart example." So `FastMCP` is the 1.x name; current 2.x is `MCPServer`.

## 12. pygit2 and git log
- pygit2 1.21.0, 2026-11-04; PyPI license "GPLv2 with linking exception"; Windows wheels: yes (23 win files, e.g. `pygit2-1.21.0-cp311-cp311-win_amd64.whl`). COPYING: "LINKING EXCEPTION. In addition to the permissions in the GNU General Public License, the authors give you unlimited permission to link the compiled version of this library into combinations with other programs, and to distribute those combinations without any restriction coming from the use of this file. (The General Public License restrictions do apply in other respects; for example, they cover modification of the file, and distribution when not linked into a combined executable.)" https://raw.githubusercontent.com/libgit2/pygit2/master/COPYING ; https://github.com/libgit2/pygit2
- git-log docs (https://git-scm.com/docs/git-log): "--numstat: Similar to --stat, but shows number of added and deleted lines in decimal notation and pathname without abbreviation, to make it more machine friendly. For binary files, outputs two - instead of saying 0 0." "--name-status: Show only the name(s) and status of each changed file." "-M[<n>], --find-renames[=<n>]: If generating diffs, detect and report renames for each commit. For following files across renames while traversing history, see --follow. ... The default similarity index is 50%."

## 13. scikit-learn, mapie
- scikit-learn 1.9.1, 2026-09-10; license expression BSD-3-Clause (COPYING "BSD 3-Clause License, Copyright (c) 2007-2026 The scikit-learn developers"); Windows wheels: yes.
- Source docstrings: `class IsotonicRegression(...)`: "Isotonic regression model." (sklearn/isotonic.py). `class CalibratedClassifierCV(...)`: "Calibrate probabilities using isotonic, sigmoid, or temperature scaling." (sklearn/calibration.py).
- mapie 1.6.0, 2026-10-19; license expression BSD-3-Clause (LICENSE: "BSD 3-Clause License, Copyright (c) 2021, Vianney TAQUET, ... MAPIE contributors"); pure Python wheel. README: "An open-source Python library for quantifying uncertainties and controlling the risks of machine learning models."; features list: "**Control risks** of more complex tasks such as multi-label classification"; references include "Conformal Risk Control" (Angelopoulos et al. 2022) and "Learn Then Test". The phrase "conformal risk control for multi-label classification" in one sentence is not stated; the README says risk control including multi-label classification and cites Conformal Risk Control. https://github.com/scikit-learn-contrib/MAPIE

## 14. watchdog
- 7.1.1, 2026-11-21; PyPI license "Apache-2.0"; Windows wheels: yes (`watchdog-7.1.1-py3-none-win_amd64.whl`, win32, win_arm64). Summary "Filesystem events monitoring". https://github.com/gorakhargosh/watchdog

## Summary table

| library | licence | version, date | Windows wheel | source URL |
|---|---|---|---|---|
| tree-sitter (core) | MIT | not collected | n/a | https://github.com/tree-sitter/tree-sitter |
| tree-sitter (PyPI) | MIT | 0.27.0, 2026-11-23 | yes (win_amd64, win_arm64) | https://pypi.org/project/tree-sitter/ |
| tree-sitter-language-pack | MIT | 1.28.0, 2026-11-26 | yes (abi3 win_amd64) | https://github.com/xberg-io/tree-sitter-language-pack |
| bm25s | MIT | 0.3.17, 2026-11-27 | pure Python (py3-none-any) | https://github.com/xhluca/bm25s |
| tantivy (PyPI) / Rust tantivy | MIT | 0.27.0, 2026-10-22 | yes (abi3 win_amd64) | https://github.com/quickwit-oss/tantivy-py |
| SQLite FTS5 | public domain | not collected | n/a | https://sqlite.org/fts5.html |
| faiss-cpu | MIT | 1.16.0, 2026-11-10 | yes; faiss-gpu: Linux only | https://github.com/facebookresearch/faiss |
| lightgbm | MIT | 4.7.0, 2026-07-18 | yes (win_amd64) | https://github.com/lightgbm-org/LightGBM |
| sentence-transformers | Apache-2.0 | 6.3.0, 2026-11-11 | pure Python | https://github.com/huggingface/sentence-transformers |
| transformers | Apache-2.0 | 5.24.1, 2026-11-24 | pure Python | https://github.com/huggingface/transformers |
| torch | multi (Apache-2.0, BSD-3, MIT, ...) | 2.15.0, 2026-10-28 | yes (CUDA cu132/cu134 on get-started) | https://pytorch.org/get-started/locally/ |
| onnxruntime-gpu | MIT | 1.32.0, 2026-11-13 | yes (win_amd64) | https://onnxruntime.ai |
| text-embeddings-inference | Apache-2.0 | v1.10.0, 2026-11-25 (GitHub) | Windows not stated | https://github.com/huggingface/text-embeddings-inference |
| mcp | MIT | 2.3.0, 2026-10-02 | pure Python | https://github.com/modelcontextprotocol/python-sdk |
| pygit2 | GPLv2 with linking exception | 1.21.0, 2026-11-04 | yes (win_amd64) | https://github.com/libgit2/pygit2 |
| scikit-learn | BSD-3-Clause | 1.9.1, 2026-09-10 | yes (win_amd64) | https://github.com/scikit-learn/scikit-learn |
| mapie | BSD-3-Clause | 1.6.0, 2026-10-19 | pure Python | https://github.com/scikit-learn-contrib/MAPIE |
| watchdog | Apache-2.0 | 7.1.1, 2026-11-21 | yes (win_amd64) | https://github.com/gorakhargosh/watchdog |
