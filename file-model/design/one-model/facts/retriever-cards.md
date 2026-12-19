# Retriever model cards: facts as published (read 2026-11-30)

Sources per model, all read as raw text with curl:
- api = `https://huggingface.co/api/models/<id>` (JSON key given)
- card = `https://huggingface.co/<id>/raw/main/README.md`
- config = `config.json`; sbert = `sentence_bert_config.json`; pool = `1_Pooling/config.json`; cst = `config_sentence_transformers.json`
- tree = `https://huggingface.co/api/models/<id>/tree/main` (file sizes in bytes; GB here = 10^9 bytes)

Each value is marked card, config, api, tree or computed. "not stated" where the sources are silent.
All eight ids exist (api returned a record; none gated: `gated: false`).

## 1. nomic-ai/CodeRankEmbed
- exists: yes (api).
- parameters: 136,731,648 (api `safetensors.total`); card: "137M bi-encoder".
- weights: model.safetensors 546,938,168 B = 0.547 GB (tree); precision F32 (api `safetensors.parameters.F32`; config `torch_dtype: float32`).
- licence: `mit` (api `cardData.license`; card front matter `license: mit`). No gate (api `gated: false`). No non-commercial clause stated.
- architecture/base: encoder (config `model_type: nomic_bert`, `architectures: ["NomicBertModel"]`). Card: "Our encoder is initialized with Arctic-Embed-M-Long, a 137M parameter text encoder" (card, Training); api `base_model: Snowflake/snowflake-arctic-embed-m-long` (confirms item 8).
- max input: 8192 (card "supporting 8192 context length"; sbert `max_seq_length: 8192`; config `max_position_embeddings: 8192`).
- dimension 768 (pool `word_embedding_dimension`; config hidden size 768, 12 layers). Pooling: CLS (pool `pooling_mode_cls_token: true`). Matryoshka: not stated.
- query prefix (card): "Represent this query for searching relevant code" - card's code uses `'Represent this query for searching relevant code: Calculate the n-th factorial'`; card says "the query prompt *must* include the following *task instruction prefix*". Documents: no prefix.
- training (card): "contrastively fine-tuned with InfoNCE loss on a 21 million example high-quality dataset we curated called CoRNStack"; shared weights for text and code encoder.
- trust_remote_code: yes (card `SentenceTransformer("nomic-ai/CodeRankEmbed", trust_remote_code=True)`; api tag `custom_code`, `auto_map` to `modeling_hf_nomic_bert`).
- memory at use: not stated by card; computed fp16 = 136,731,648 x 2 = 0.273 GB (weights only).
- release: createdAt 2024-11-03T19:47:00Z (api); lastModified 2025-06-24.

## 2. Salesforce/SweRankEmbed-Small
- exists: yes (api).
- parameters: 136,731,648 (api); card "a 137M bi-encoder".
- weights: model.safetensors 273,474,944 B = 0.273 GB (tree); BF16 (api; config `torch_dtype: bfloat16`).
- licence: `cc-by-nc-4.0` (api, card front matter). Non-commercial by licence name. No gate (`gated: false`).
- architecture/base: encoder, NomicBertModel (config). api/card `base_model: nomic-ai/CodeRankEmbed` (so a fine-tune of item 1). config `auto_map` points at `Snowflake/snowflake-arctic-embed-m-long--modeling_hf_nomic_bert...`.
- max input: 8192 (card "supporting 8192 context length"; sbert 8192; config 8192). Card's transformers example uses max_length=512.
- dimension 768; pooling CLS (pool `pooling_mode_cls_token: true`; card code `model(**tokens)[0][:, 0]`). Matryoshka: not stated.
- query prefix (card): "Represent this query for searching relevant code: " (card, "Important: the query prompt must include the following task instruction prefix"); cst `prompts.query` = "Represent this query for searching relevant code: ". Documents: no prefix.
- training (card): "trained on large-scale issue localization data collected from public python github repositories".
- trust_remote_code: yes (card `SentenceTransformer("Salesforce/SweRankEmbed-Small", trust_remote_code=True)`; tag `custom_code`).
- memory at use: not stated; computed fp16 = 0.273 GB.
- release: createdAt 2025-06-24T16:43:40Z (api).

## 3. Salesforce/SweRankEmbed-Large
- exists: yes (api).
- parameters: 7,069,121,024 (api `safetensors.total`); card "a 7B bi-encoder".
- weights: three shards 4,874,663,928 + 4,932,750,280 + 4,330,864,528 = 14,138,278,736 B = 14.14 GB (tree); BF16 (api; config `torch_dtype: bfloat16`).
- licence: `cc-by-nc-4.0` (api, card). Non-commercial by licence name. No gate.
- architecture/base: decoder LLM used as embedder (config `Qwen2Model`, `model_type: qwen2`, hidden 3584, 28 layers). api/card `base_model: Alibaba-NLP/gte-Qwen2-7B-instruct`.
- max input: sbert `max_seq_length: 32768`; config `max_position_embeddings: 131072`; card sets `max_length = 8192` and `model.max_seq_length = 8192` ("In case you want to reduce the maximum length"). Card gives no single context-length statement beyond that.
- dimension 3584 (pool `word_embedding_dimension`); pooling last token (pool `pooling_mode_lasttoken: true`; card `last_token_pool`). Matryoshka: not stated.
- query prefix (card): "Instruct: Given a github issue, identify the code that needs to be changed to fix the issue.\nQuery: " (card, "Important: the query prompt must include..."; same in cst `prompts.query`). Documents: no prefix.
- training (card): "trained on large-scale issue localization data collected from public python github repositories".
- trust_remote_code: yes (card examples; tag `custom_code`). Card requirements: "transformers>=4.39.2, flash_attn>=2.5.6".
- memory at use: not stated; computed fp16 = 7,069,121,024 x 2 = 14.14 GB (weights only).
- release: createdAt 2025-06-24T16:47:53Z (api).

## 4. Qwen/Qwen3-Embedding-0.6B
- exists: yes (api).
- parameters: 595,776,512 (api); card "Number of Parameters: 0.6B".
- weights: model.safetensors 1,191,586,416 B = 1.19 GB (tree); BF16 (api; config `torch_dtype: bfloat16`).
- licence: `apache-2.0` (api, card). No gate.
- architecture/base: decoder LLM used as embedder (config `Qwen3ForCausalLM`, `model_type: qwen3`, hidden 1024, 28 layers). api/card `base_model: Qwen/Qwen3-0.6B-Base`.
- max input: card "Context Length: 32k"; table "32K"; config `max_position_embeddings: 32768`. (Card's example code uses `max_length = 8192`.)
- dimension: card "Up to 1024, supports user-defined output dimensions ranging from 32 to 1024"; table "MRL Support: Yes". Pooling: last token (pool `pooling_mode_lasttoken: true`; card `last_token_pool`, tokenizer `padding_side='left'`).
- query prefix (card): `Instruct: {task_description}\nQuery:{query}`, example task "Given a web search query, retrieve relevant passages that answer the query"; cst `prompts.query` = "Instruct: Given a web search query, retrieve relevant passages that answer the query\nQuery:", `prompts.document` = "". Card: "No need to add instruction for retrieval documents"; "not using an `instruct` on the query side can lead to a drop in retrieval performance by approximately 1% to 5%".
- training (card): not stated as a data list; card says it is built "upon the dense foundational models of the Qwen3 series" (details deferred to blog/paper). Training data: not stated.
- trust_remote_code: no (not used in the card; no `custom_code` tag; no `auto_map` in config).
- memory at use: not stated in the card text read (hardware requirements deferred to blog); computed fp16 = 595,776,512 x 2 = 1.19 GB.
- release: createdAt 2025-06-03T14:25:32Z (api); lastModified 2026-04-20.

## 5. Alibaba-NLP/gte-modernbert-base
- exists: yes (api).
- parameters: 149,014,272 (api); card "Model Size: 149M".
- weights: model.safetensors 298,041,568 B = 0.298 GB (tree; also pytorch_model.bin 298,046,586 B); F16 (api `F16`; config `torch_dtype: float16`).
- licence: `apache-2.0` (api, card). No gate.
- architecture/base: encoder (config `ModernBertModel`, 22 layers, hidden 768). api/card `base_model: answerdotai/ModernBERT-base` (finetune).
- max input: card "Max Input Length: 8192 tokens"; config `max_position_embeddings: 8192`.
- dimension: card "Output Dimension: 768". Pooling: CLS (pool `pooling_mode_cls_token: true`). Matryoshka: not stated.
- query prefix: none (cst `prompts: {}`; card examples show no prefix).
- training (card): "follows the training scheme of the previous GTE models, with the only difference being that the pre-training language model base has been replaced from GTE-MLM to ModernBert"; data not stated (deferred to the mGTE paper).
- trust_remote_code: no (no `custom_code` tag; no `auto_map`).
- memory at use: not stated; computed fp16 = 0.298 GB.
- release: createdAt 2025-01-20T03:03:48Z (api); lastModified 2025-07-04.

## 6. nomic-ai/nomic-embed-code
- exists: yes (api).
- parameters: 7,070,619,136 (api); card "Total Parameters: 7B".
- weights: six shards totalling 4,976,686,992 + 4,778,621,952 + 4,932,743,600 + 4,932,743,624 + 4,998,851,880 + 3,662,864,928 = 28,282,512,976 B = 28.28 GB (tree); F32 (api; config `torch_dtype: float32`).
- licence: `apache-2.0` (api, card). No gate.
- architecture/base: decoder LLM used as embedder (config `Qwen2Model`, hidden 3584, 28 layers). api/card `base_model: Qwen/Qwen2.5-Coder-7B-Instruct`.
- max input: sbert `max_seq_length: 32768`; config `max_position_embeddings: 32768`. Card: not stated.
- dimension 3584 (pool); pooling last token (pool `pooling_mode_lasttoken: true`; card `last_token_pooling`). Matryoshka: not stated.
- query prefix (card, transformers example): 'Represent this query for searching relevant code: Calculate the n-th factorial'; cst `prompts.query` = "Represent this query for searching relevant code: " (card SentenceTransformers example uses `prompt_name="query"`). Documents: no prefix.
- training (card): "Trained on the CoRNStack dataset with dual-consistency filtering and progressive hard negative mining"; languages Python, Java, Ruby, PHP, JavaScript, Go.
- trust_remote_code: no (card examples omit it; no `custom_code` tag).
- memory at use: not stated; computed fp16 = 7,070,619,136 x 2 = 14.14 GB.
- release: createdAt 2025-03-24T15:31:52Z (api).

## 7. jinaai/jina-code-embeddings-0.5b
- exists: yes (api).
- parameters: 494,032,768 (api); the card gives no parameter count in the lines read.
- weights: model.safetensors 988,096,088 B = 0.988 GB (tree); BF16 (api; card "Model DType: BFloat 16").
- licence: `cc-by-nc-4.0` (api, card front matter). Non-commercial by licence name. No gate (`gated: false`).
- architecture/base: decoder LLM used as embedder (config `Qwen2ForCausalLM`, hidden 896, 24 layers). Card "Base Model: Qwen2.5-Coder-0.5B"; api `base_model: Qwen/Qwen2.5-Coder-0.5B`.
- max input: card "Max Sequence Length: 32768" (config `max_position_embeddings: 32768`). Card example uses MAX_LENGTH = 8192.
- dimension: card "Embedding Vector Dimension: 896"; "Matryoshka dimensions: 64, 128, 256, 512, 896". Pooling: card "Last-token pooling" (pool `pooling_mode_lasttoken: true`).
- query prefix (card `INSTRUCTION_CONFIG`; same in cst): nl2code query "Find the most relevant code snippet given the following query:\n"; nl2code document "Candidate code snippet:\n". Others: code2code query "Find an equivalent code snippet given the following code snippet:\n"; code2nl query "Find the most relevant comment given the following code snippet:\n", document "Candidate comment:\n"; code2completion query "Find the most relevant completion given the following start of code snippet:\n", document "Candidate completion:\n"; qa query "Find the most relevant answer given the following question:\n", document "Candidate answer:\n". Documents also get a prefix here (e.g. "Candidate code snippet:\n").
- training (card): not stated; "Please refer to our technical report of jina-code-embeddings for training details".
- trust_remote_code: no (not in card examples; no `custom_code` tag).
- memory at use: not stated; computed fp16 = 494,032,768 x 2 = 0.988 GB.
- release: createdAt 2025-08-19T14:30:17Z (api); lastModified 2025-10-02.

## 8. Snowflake/snowflake-arctic-embed-m-long
- exists: yes (api). Confirmed as CodeRankEmbed's base: CodeRankEmbed card "Our encoder is initialized with Arctic-Embed-M-Long, a 137M parameter text encoder supporting an extended context length of 8,192 tokens"; api `base_model` of CodeRankEmbed.
- parameters: 136,731,648 (api).
- weights: model.safetensors 546,938,168 B = 0.547 GB (tree); F32 (api; config float32).
- licence: `apache-2.0` (api, card). No gate.
- architecture/base: encoder, NomicBertModel (config). Card: "Based on the nomic-ai/nomic-embed-text-v1-unsupervised model". api lists no `base_model` field.
- max input: card "Without the use of RPE, this model supports up to 2048 tokens. With RPE, it can scale to 8192"; sbert 8192; config 8192. For more than 2048 tokens the card says to load with `rotary_scaling_factor=2`.
- dimension 768 (pool); pooling CLS (card "use the CLS token"; pool `pooling_mode_cls_token: true`). Matryoshka: not stated.
- query prefix (card): 'Represent this sentence for searching relevant passages: ' ("just on the query").
- training (card): "trained by leveraging existing open-source text representation models ... in a multi-stage pipeline"; this model is based on nomic-embed-text-v1-unsupervised.
- trust_remote_code: yes (card `trust_remote_code=True`; tag `custom_code`).
- memory at use: not stated; computed fp16 = 0.273 GB.
- release: createdAt 2024-04-12T13:52:31Z (api); lastModified 2024-12-13.

## Summary table

| # | id | params | weights on disk | licence (api) | base / type | max input | dim, pooling | query prefix | trust_remote_code | fp16 memory (computed) | created |
|---|----|--------|-----------------|---------------|-------------|-----------|--------------|--------------|-------------------|------------------------|---------|
| 1 | nomic-ai/CodeRankEmbed | 136.7M | 0.547 GB F32 | mit | encoder (NomicBert); from arctic-embed-m-long | 8192 | 768, CLS | "Represent this query for searching relevant code: " | yes | 0.27 GB | 2024-11-03 |
| 2 | Salesforce/SweRankEmbed-Small | 136.7M | 0.273 GB BF16 | cc-by-nc-4.0 | encoder; from CodeRankEmbed | 8192 | 768, CLS | "Represent this query for searching relevant code: " | yes | 0.27 GB | 2025-06-24 |
| 3 | Salesforce/SweRankEmbed-Large | 7.07B | 14.14 GB BF16 | cc-by-nc-4.0 | Qwen2 decoder; from gte-Qwen2-7B-instruct | 32768 (sbert); card uses 8192 | 3584, last token | "Instruct: Given a github issue, identify the code that needs to be changed to fix the issue.\nQuery: " | yes | 14.14 GB | 2025-06-24 |
| 4 | Qwen/Qwen3-Embedding-0.6B | 595.8M | 1.19 GB BF16 | apache-2.0 | Qwen3 decoder; from Qwen3-0.6B-Base | 32K (card) | 1024 (MRL 32-1024), last token | "Instruct: {task}\nQuery:{query}" | no | 1.19 GB | 2025-06-03 |
| 5 | Alibaba-NLP/gte-modernbert-base | 149.0M | 0.298 GB F16 | apache-2.0 | encoder (ModernBERT); from ModernBERT-base | 8192 | 768, CLS | none | no | 0.30 GB | 2025-01-20 |
| 6 | nomic-ai/nomic-embed-code | 7.07B | 28.28 GB F32 | apache-2.0 | Qwen2 decoder; from Qwen2.5-Coder-7B-Instruct | 32768 (sbert, config) | 3584, last token | "Represent this query for searching relevant code: " | no | 14.14 GB | 2025-03-24 |
| 7 | jinaai/jina-code-embeddings-0.5b | 494.0M | 0.988 GB BF16 | cc-by-nc-4.0 | Qwen2 decoder; from Qwen2.5-Coder-0.5B | 32768 (card) | 896 (MRL 64-896), last token | "Find the most relevant code snippet given the following query:\n" (nl2code) | no | 0.99 GB | 2025-08-19 |
| 8 | Snowflake/snowflake-arctic-embed-m-long | 136.7M | 0.547 GB F32 | apache-2.0 | encoder (NomicBert); from nomic-embed-text-v1-unsupervised | 8192 (2048 without RPE) | 768, CLS | "Represent this sentence for searching relevant passages: " | yes | 0.27 GB | 2024-04-12 |
