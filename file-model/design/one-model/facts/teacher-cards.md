# Teacher-candidate model cards and two graphics cards (facts only)

Collected 2026-11-30. Sources: Hugging Face API (api), raw README (card), raw config.json (config), file tree (api); NVIDIA product pages (maker page). "computed" = my arithmetic. Only public ids were sent in requests.
Computed memory: fp16 = parameters x 2 bytes; 4-bit = parameters x 0.5 bytes x 1.10 (weights only, no KV cache or activations).

## Part 1. Models

All seven ids exist (api returned a record for each).

### 1. Salesforce/SweRankLLM-Small
- Parameters: 7,612,756,480 BF16 (api). Weights 15.23 GB, bf16 (api file sizes; config torch_dtype bfloat16).
- Licence: `cc-by-nc-4.0` (api tag; card header `license: cc-by-nc-4.0`). Non-commercial by the tag; the card has no further clause text.
- Base: api lists `nomic-ai/CodeRankLLM`; card text: "a 7B LLM based on `Qwen2.5-Coder-7B-Instruct` finetuned for listwise code-reranking" (card).
- Kind: listwise reranker (card, quoted above). Card: "When combined with performant code retrievers like `SweRankEmbed`, it significantly enhances the quality of results for software issue localization."
- Max context: 32768 (config max_position_embeddings; hidden 3584, 28 layers). Card: not stated.
- Input/output format: not stated on the card (it points to a blog, a paper and an evaluation script on GitHub; not read).
- Trained on: "large-scale issue localization data collected from public python github repositories" (card).
- Memory: fp16 15.23 GB (computed); 4-bit about 4.19 GB (computed).
- Created: 2025-06-24 (api createdAt).

### 2. Salesforce/SweRankLLM-Large
- Parameters: 32,759,790,592 BF16 (api). Weights 65.52 GB, bf16 (api).
- Licence: `cc-by-nc-4.0` (api tag and card header). Non-commercial by the tag; no further clause on the card.
- Base: `Qwen/Qwen2.5-32B-Instruct` (api; card: "a 32B LLM based on `Qwen2.5-32B-Instruct` finetuned for listwise code-reranking").
- Kind: listwise reranker (card). Same sentence on SweRankEmbed and issue localization as Small.
- Max context: 32768 (config; hidden 5120, 64 layers). Card: not stated.
- Input/output format: not stated on the card.
- Trained on: same sentence as Small: issue localization data from public python github repositories (card).
- Memory: fp16 65.52 GB (computed); 4-bit about 18.02 GB (computed).
- Created: 2025-06-24 (api).

### 3. nomic-ai/CodeRankLLM
- Parameters: 7,612,756,480 BF16 (api). Weights 15.23 GB, bf16 (api).
- Licence: `mit` (api tag, card header). No non-commercial clause.
- Base: `Qwen/Qwen2.5-Coder-7B-Instruct` (api, card).
- Kind: "`CodeRankLLM` is a 7B LLM fine-tuned for listwise code-reranking." (card). "Our code reranker is based on LLM-based listwise reranking, which has gained prominence for the ability to score multiple passages simultaneously."
- Max context: 32768 (config; hidden 3584, 28 layers). Card: not stated.
- Input/output format: not stated on the card (it points to an evaluation script on GitHub; not read).
- Trained on: "50,000 <query, positive, negatives> tuples from our high-quality dataset CoRNStack", with orderings supplied by Qwen-2.5-32B-Instruct as ranking supervision; fine-tuned with a next-token language-modelling objective (card).
- Memory: fp16 15.23 GB (computed); 4-bit about 4.19 GB (computed).
- Created: 2024-11-08 (api).

### 4. Qwen/Qwen3-Reranker-8B
- Parameters: 8,188,548,096 BF16 (api); card says "8B". Weights 16.38 GB, bf16 (api).
- Licence: `apache-2.0` (api, card). No restriction clause.
- Base: `Qwen/Qwen3-8B-Base` (api, card).
- Kind: "Model Type: Text Reranking" (card). It is pointwise: the card code takes the logits of the tokens "yes" and "no" at the last position and returns the probability of "yes"; the system prompt says "the answer can only be \"yes\" or \"no\"."
- Max context: card "Context Length: 32k"; config max_position_embeddings 40960 (hidden 4096, 36 layers). The card's example sets max_length = 8192.
- Input format (card): `<Instruct>: {instruction}\n<Query>: {query}\n<Document>: {doc}` inside a chat template with system text "Judge whether the Document meets the requirements based on the Query and the Instruct provided. Note that the answer can only be "yes" or "no"." Output: one score per query-document pair (probability of "yes"). Default instruction: "Given a web search query, retrieve relevant passages that answer the query".
- Trained on: not stated in the card text read (the card points to a blog and GitHub; not read). Card says it builds on "the dense foundational models of the Qwen3 series".
- Memory: fp16 16.38 GB (computed); 4-bit about 4.50 GB (computed).
- Created: 2025-05-29 (api).

### 5. Qwen/Qwen2.5-Coder-32B-Instruct
- Parameters: 32,763,876,352 BF16 (api); card "32.5B", non-embedding 31.0B. Weights 65.53 GB, bf16 (api).
- Licence: `apache-2.0` (api, card), with a license_link to the repo LICENSE. No restriction clause.
- Base: `Qwen/Qwen2.5-Coder-32B` (api, card).
- Kind: general code LLM: "Qwen2.5-Coder is the latest series of Code-Specific Qwen large language models"; "Type: Causal Language Models", instruction-tuned (card).
- Max context: card "Context Length: Full 131,072 tokens"; card also says "The current `config.json` is set for context length up to 32,768 tokens" and long input needs YaRN. Config: 32768 (hidden 5120, 64 layers).
- Format: chat messages through `apply_chat_template`, free text out (card quickstart).
- Trained on: "we scale up the training tokens into 5.5 trillion including source code, text-code grounding, Synthetic data, etc." (card).
- Memory: fp16 65.53 GB (computed); 4-bit about 18.02 GB (computed).
- Created: 2024-11-06 (api).

### 6. Qwen/Qwen2.5-Coder-7B-Instruct
- Parameters: 7,615,616,512 BF16 (api); card "7.61B", non-embedding 6.53B. Weights 15.23 GB, bf16 (api).
- Licence: `apache-2.0` (api, card). No restriction clause.
- Base: `Qwen/Qwen2.5-Coder-7B` (api, card).
- Kind: general code LLM, causal, instruction-tuned (card; same intro text as the 32B).
- Max context: card "Full 131,072 tokens" (YaRN needed beyond 32,768); config 32768 (hidden 3584, 28 layers).
- Format: chat template in, free text out (card).
- Trained on: same 5.5-trillion-token statement as the 32B (card).
- Memory: fp16 15.23 GB (computed); 4-bit about 4.19 GB (computed).
- Created: 2024-09-17 (api).

### 7. Qwen/Qwen3-Embedding-8B
- Parameters: 7,567,295,488 BF16 (api); card "8B". Weights 15.13 GB, bf16 (api).
- Licence: `apache-2.0` (api, card). No restriction clause.
- Base: `Qwen/Qwen3-8B-Base` (api, card).
- Kind: embedder: "Model Type: Text Embedding"; "Embedding Dimension: Up to 4096, supports user-defined output dimensions ranging from 32 to 4096" (card). Last-token pooling in the card code.
- Max context: card "Context Length: 32k"; config 40960 (hidden 4096, 36 layers).
- Input/output format (card): queries as `Instruct: {task}\nQuery:{query}`; documents with no instruction; output one vector per text.
- Trained on: not stated in the card text read (points to blog and GitHub). Card: supports "100+ Languages", "various programming languages".
- Memory: fp16 15.13 GB (computed); 4-bit about 4.16 GB (computed).
- Created: 2025-06-03 (api).

## Part 2. Graphics cards (NVIDIA pages, fetched by curl)

### NVIDIA RTX PRO 6000 Blackwell
Page `nvidia.com/.../professional-desktop-gpus/rtx-pro-6000/`: "equipped with 96 GB of ultra-fast GDDR7 memory"; spec line "Memory Configuration 96 GB GDDR7 with error-correcting code (ECC)"; "Memory Bandwidth 1792 GB/sec" (maker page).
Variants on the family page `.../rtx-pro-6000-family/` (maker page): the row reads "GPU Memory 96 GB GDDR7 with error-correcting code (ECC)" three times, for Server Edition, Workstation Edition and Max-Q Workstation Edition. The mapping of columns to names is by the power row (400-600 W passive, 600 W, 300 W); the heading-to-column order was not read cell by cell.
- Workstation Edition: 96 GB GDDR7 ECC, 600 W
- Max-Q Workstation Edition: 96 GB GDDR7 ECC, 300 W
- Server Edition: 96 GB GDDR7 ECC, 400-600 W, passive
Older RTX 6000 Ada (page `.../workstations/rtx-6000/`): "48GB GDDR6 with error-correcting code (ECC)" (maker page).

### GeForce RTX 5070
Page `.../geforce/graphics-cards/50-series/rtx-5070-family/` spec table: columns RTX 5070 Ti and RTX 5070 (CUDA cores 8960 and 6144); "Standard Memory Config 16 GB GDDR7 | 12 GB GDDR7"; "Memory Interface Width 256-bit | 192-bit". So RTX 5070 = 12 GB GDDR7, 192-bit (maker page; column order inferred from the CUDA-core row, 6144 = 5070).

## Summary table

| Item | Params | Weights (bf16) | Licence tag | Base | Kind | Context | fp16 mem (computed) | 4-bit mem (computed) | Created |
|---|---|---|---|---|---|---|---|---|---|
| SweRankLLM-Small | 7.61 B (api) | 15.23 GB (api) | cc-by-nc-4.0 | CodeRankLLM / Qwen2.5-Coder-7B-Instruct | listwise reranker (card) | 32768 (config) | 15.23 GB | 4.19 GB | 2025-06-24 |
| SweRankLLM-Large | 32.76 B (api) | 65.52 GB (api) | cc-by-nc-4.0 | Qwen2.5-32B-Instruct | listwise reranker (card) | 32768 (config) | 65.52 GB | 18.02 GB | 2025-06-24 |
| CodeRankLLM | 7.61 B (api) | 15.23 GB (api) | mit | Qwen2.5-Coder-7B-Instruct | listwise reranker (card) | 32768 (config) | 15.23 GB | 4.19 GB | 2024-11-08 |
| Qwen3-Reranker-8B | 8.19 B (api) | 16.38 GB (api) | apache-2.0 | Qwen3-8B-Base | pointwise yes/no reranker (card code) | 32k card; 40960 config | 16.38 GB | 4.50 GB | 2025-05-29 |
| Qwen2.5-Coder-32B-Instruct | 32.76 B (api) | 65.53 GB (api) | apache-2.0 | Qwen2.5-Coder-32B | general code LLM | 131,072 card; 32768 config | 65.53 GB | 18.02 GB | 2024-11-06 |
| Qwen2.5-Coder-7B-Instruct | 7.62 B (api) | 15.23 GB (api) | apache-2.0 | Qwen2.5-Coder-7B | general code LLM | 131,072 card; 32768 config | 15.23 GB | 4.19 GB | 2024-09-17 |
| Qwen3-Embedding-8B | 7.57 B (api) | 15.13 GB (api) | apache-2.0 | Qwen3-8B-Base | embedder | 32k card; 40960 config | 15.13 GB | 4.16 GB | 2025-06-03 |

| Card | Memory (maker page) |
|---|---|
| RTX PRO 6000 Blackwell Workstation Edition | 96 GB GDDR7 ECC |
| RTX PRO 6000 Blackwell Max-Q Workstation Edition | 96 GB GDDR7 ECC |
| RTX PRO 6000 Blackwell Server Edition | 96 GB GDDR7 ECC |
| RTX 6000 Ada | 48 GB GDDR6 ECC |
| GeForce RTX 5070 | 12 GB GDDR7 |
