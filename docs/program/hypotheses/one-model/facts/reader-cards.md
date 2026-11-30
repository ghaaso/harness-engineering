# Reranker model cards: facts (collected 2026-11-30)

Sources read as raw text, no summaries: `https://huggingface.co/api/models/<id>` (tag "api"), `.../<id>/raw/main/README.md` ("card"), `.../raw/main/config.json` ("config"), `.../api/models/<id>/tree/main` (file sizes, "api"). Only the public model id went into any request. "computed" = my arithmetic. "not stated" = the sources are silent. All seven ids exist (the API returned JSON for each).
GB here = 10^9 bytes.

## 1. Qwen/Qwen3-Reranker-0.6B
- exists: yes (api)
- parameters: 595,776,512 (api, safetensors.total; card says "0.6B"). Weights: model.safetensors 1,191,588,280 B = 1.19 GB, BF16 (api tree; safetensors.parameters BF16)
- licence: apache-2.0 (api/card `license: apache-2.0`); no gate (api gated:false); no non-commercial clause stated
- architecture: decoder LLM scored by yes/no token logit. config architectures `Qwen3ForCausalLM`. Card code: `batch_scores = model(**inputs).logits[:, -1, :]` then `token_true_id`/`token_false_id` = "yes"/"no". Base: `Qwen/Qwen3-0.6B-Base` (api/card base_model). The card also offers a sentence-transformers CrossEncoder wrapper.
- pointwise or listwise: pointwise, one (query, doc) pair per pass (card: `pairs = [format_instruction(task, query, doc) for query, doc in zip(queries, documents)]`, one prompt per pair)
- max input tokens: card "Context Length: 32k"; config max_position_embeddings 40960; card code sets `max_length = 8192` (vLLM example `max_model_len=10000`)
- input template (card, transformers code): prefix `"<|im_start|>system\nJudge whether the Document meets the requirements based on the Query and the Instruct provided. Note that the answer can only be \"yes\" or \"no\".<|im_end|>\n<|im_start|>user\n"`; body `"<Instruct>: {instruction}\n<Query>: {query}\n<Document>: {doc}"`; suffix `"<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n"`. Default instruction: `'Given a web search query, retrieve relevant passages that answer the query'`. (The vLLM example on the card puts blank lines between the three fields: `<Instruct>: {instruction}\n\n<Query>: {query}\n\n<Document>: {doc}`.) Card tip: dropping the instruct costs "approximately 1% to 5%".
- score: card transformers code: `torch.stack([false_vector, true_vector], dim=1)`, `log_softmax(dim=1)`, `batch_scores[:, 1].exp()`, i.e. softmax over the no/yes logits (probability of "yes"). vLLM code: `score = true_score / (true_score + false_score)`. CrossEncoder path: "By default, scores are raw logit differences. To get 0-1 probability scores, pass a Sigmoid activation function".
- fine-tuning: not stated on the card (card links blog/GitHub; no training code on it)
- trust_remote_code: not mentioned, not in any snippet. Versions: "Requires transformers>=4.51.0" (earlier gives `KeyError: 'qwen3'`); "Requires vllm>=0.8.5"; sentence_transformers for CrossEncoder (version not stated)
- memory at use: not stated on the card (it refers to blog/GitHub). Computed: 595,776,512 x 2 B = 1.19 GB (fp16)
- release date: 2025-05-29T13:30:45.000Z (api createdAt)

## 2. BAAI/bge-reranker-v2-m3
- exists: yes
- parameters: 567,755,777 (api). Weights: model.safetensors 2,271,071,852 B = 2.27 GB, F32 (api; config torch_dtype float32)
- licence: apache-2.0 (api/card); gated:false; no non-commercial clause stated
- architecture: encoder with a classification head. config architectures `XLMRobertaForSequenceClassification`; card code `AutoModelForSequenceClassification`, `model(**inputs, return_dict=True).logits.view(-1, )`. Base: card model-list table, "Base model" column: `bge-m3` (api base_model field not set). Card: "reranker uses question and document as input and directly output similarity instead of embedding."
- pointwise or listwise: pointwise (pairs `[['what is panda?', 'hi'], [...]]`)
- max input tokens: config max_position_embeddings 8194; the card states no limit; card example uses `max_length=512`
- input template: none. A plain (query, passage) pair: `reranker.compute_score(['query', 'passage'])` or `tokenizer(pairs, padding=True, truncation=True, return_tensors='pt', max_length=512)`
- score: raw logit (`print(score) # -5.65234375`); "You can map the scores into 0-1 by set "normalize=True", which will apply sigmoid function to the score" (card)
- fine-tuning: the card has a "Fine-tune" section using FlagEmbedding (`torchrun ... -m FlagEmbedding.llm_reranker.finetune_for_instruction.run`, LoRA flags). The commands shown are for the LLM-based reranker (`--model_name_or_path google/gemma-2b`) and the layerwise reranker (`openbmb/MiniCPM-2B-dpo-bf16`); no command for the plain cross-encoder (this model) is shown. Data format: `{"query": str, "pos": List[str], "neg":List[str], "prompt": str}`.
- trust_remote_code: not mentioned. Versions: `pip install -U FlagEmbedding` (no version); transformers version not stated
- memory at use: not stated. Computed: 567,755,777 x 2 B = 1.14 GB (fp16); the F32 file is 2.27 GB
- release date: 2024-03-15T13:32:18.000Z (api)

## 3. Alibaba-NLP/gte-reranker-modernbert-base
- exists: yes
- parameters: 149,605,633 (api; card "Model Size: 149M"). Weights: model.safetensors 598,436,708 B = 0.60 GB, F32 (api); the repo also has an onnx folder
- licence: apache-2.0; gated:false; none stated
- architecture: encoder with a classification head. config `ModernBertForSequenceClassification`; card uses `AutoModelForSequenceClassification`, "Model Type: Text reranker". Base: `answerdotai/ModernBERT-base`, `base_model_relation: finetune` (card)
- pointwise or listwise: pointwise (pairs)
- max input tokens: card "Max Input Length: 8192 tokens"; config 8192; card example uses `max_length=512`
- input template: none. A plain pair `["what is the capital of China?", "Beijing"]` via `tokenizer(pairs, padding=True, truncation=True, return_tensors='pt', max_length=512)`
- score: transformers: `model(**inputs, return_dict=True).logits.view(-1, ).float()` (raw logit, e.g. 2.1387). sentence-transformers: "NOTE: Sentence Transformers calls Softmax over the outputs by default, hence the scores are in [0, 1] range." (card wording)
- fine-tuning: not shown. "Training Details" says it follows the earlier GTE training scheme with ModernBERT as base and points to the mGTE paper; no fine-tuning recipe
- trust_remote_code: not needed in snippets. "Requires transformers>=4.48.0"; flash_attn optional ("not mandatory")
- memory at use: not stated. Computed: 149,605,633 x 2 B = 0.30 GB (fp16)
- release date: 2025-01-20T05:46:18.000Z (api)

## 4. mixedbread-ai/mxbai-rerank-base-v2
- exists: yes
- parameters: 494,032,768 (api; card name "ProRank-0.5B"). Weights: model.safetensors 988,097,536 B = 0.99 GB, F16 in api (config torch_dtype bfloat16)
- licence: apache-2.0; gated:false; none stated
- architecture: config `Qwen2ForCausalLM`, a decoder LLM. The card does not say how the score is read out (no yes/no statement). Base model: not stated (api base_model unset; the card cites the ProRank paper, "Prompt Warmup via Reinforcement Learning for Small Language Models Reranking", which I did not read). Training per card: "1. GRPO ... 2. Contrastive Learning 3. Preference Learning".
- pointwise or listwise: the card usage shows pairs, `pairs = [(query, doc) for doc in documents]` with CrossEncoder (pointwise at card level); listwise not stated
- max input tokens: card says only "long-context support"; config max_position_embeddings 32768
- input template: not stated on the card (the CrossEncoder and `MxbaiRerankV2` wrappers hide it)
- score: how produced not stated; CrossEncoder.predict prints raw values, e.g. `[9.750735 1.3697281 8.080784 ...]` (card)
- fine-tuning: not stated
- trust_remote_code: not mentioned. `pip install sentence_transformers` or `pip install mxbai-rerank` (versions not stated)
- memory at use: not stated. Computed: 494,032,768 x 2 B = 0.99 GB (fp16)
- release date: 2025-03-03T08:20:19.000Z (api)

## 5. mixedbread-ai/mxbai-rerank-large-v2
- exists: yes
- parameters: 1,543,714,304 (api; card "ProRank-1.5B"). Weights: model.safetensors 3,087,466,808 B = 3.09 GB, F16 (api; config bfloat16)
- licence: apache-2.0; gated:false; none stated
- architecture: config `Qwen2ForCausalLM`, hidden 1536, 28 layers. The card is the same text as model 4 (diff read: only name, base/large wording and sample scores differ). Base model: not stated.
- pointwise or listwise, max input, template, score, fine-tuning, trust_remote_code, versions: as model 4. Sample card scores `[12. 0.5 11.125 0.8125 2.8125 1.5]`; config max_position_embeddings 32768
- memory at use: not stated. Computed: 1,543,714,304 x 2 B = 3.09 GB (fp16)
- release date: 2025-03-03T08:21:49.000Z (api)

## 6. jinaai/jina-reranker-v3
- exists: yes. Card banner: "Prefer jina-reranker-v3.5 for new projects" (a successor exists; not read here)
- parameters: 596,836,352 (api; card "0.6B"). Weights: model.safetensors 1,193,708,120 B = 1.19 GB, BF16 (api)
- licence: cc-by-nc-4.0 (api/card). Card, "License": "If you need to use it beyond those platforms [AWS & Azure] or on-premises within your company, note that the model is licensed under CC BY-NC 4.0. For commercial usage inquiries, feel free to contact us." Non-commercial clause: yes. gated:false
- architecture: other form. Card: "a 0.6B parameter multilingual document reranker with a novel last but not late interaction architecture ... performs causal self-attention between query and documents within the same context window, extracting contextual embeddings from the last token of each document." "Built on Qwen3-0.6B with 28 transformer layers and a lightweight MLP projector (1024→512→256)". config architectures `JinaForRanking` (auto_map `modeling.JinaForRanking`). Base: `Qwen/Qwen3-0.6B` (card/api)
- pointwise or listwise: listwise. Card: "it processes up to 64 documents simultaneously within 131K token context"; title "Listwise Document Reranker"
- max input tokens: card "131K token context"; config max_position_embeddings 131072
- input template: not stated on the card; the call is `model.rerank(query, documents, top_n=None, return_embeddings=False)` and the template is inside the remote code
- score: how computed not stated. The card says only `relevance_score`: "Float score (higher = more relevant)" (example 0.2976, 0.2258); contextual embeddings from the last token of each document
- fine-tuning: not stated
- trust_remote_code: yes, required (card: `AutoModel.from_pretrained('jinaai/jina-reranker-v3', dtype="auto", trust_remote_code=True)`); `pip install transformers` (no version)
- memory at use: not stated. Computed: 596,836,352 x 2 B = 1.19 GB (fp16); the 131K context is not counted
- release date: 2025-09-18T08:10:25.000Z (api)

## 7. Qwen/Qwen3-Reranker-4B
- exists: yes
- parameters: 4,021,784,576 (api; card "4B"). Weights: two shards, 4,058,781,760 + 3,984,833,200 = 8,043,614,960 B = 8.04 GB, BF16 (api tree)
- licence: apache-2.0; gated:false; none stated
- architecture: as model 1: decoder LLM, yes/no logit; config `Qwen3ForCausalLM`, hidden 2560, 36 layers. Base `Qwen/Qwen3-4B-Base` (api/card)
- pointwise: yes (same card text as model 1; diff read, only name, base model and sample scores differ)
- max input tokens: card "Context Length: 32k"; config 40960; card code `max_length = 8192`
- input template and score: identical to model 1 (quoted there). CrossEncoder sample `[ 6.4375 -14.375 ]`
- fine-tuning: not stated
- trust_remote_code: not mentioned; transformers>=4.51.0, vllm>=0.8.5 (card)
- memory at use: not stated. Computed: 4,021,784,576 x 2 B = 8.04 GB (fp16)
- release date: 2025-06-03T14:46:47.000Z (api)

## Summary table

| # | id | params | weights (GB, prec.) | licence | form | pointwise / listwise | max tokens | score | fine-tune on card | remote code | created |
|---|----|--------|---------------------|---------|------|----------------------|-----------|-------|-------------------|-------------|---------|
| 1 | Qwen/Qwen3-Reranker-0.6B | 0.596 B | 1.19, BF16 | apache-2.0 | decoder LLM, yes/no logit (Qwen3ForCausalLM) | pointwise | 32k card; 40960 config | softmax over no/yes | not stated | no | 2025-05-29 |
| 2 | BAAI/bge-reranker-v2-m3 | 0.568 B | 2.27, F32 | apache-2.0 | encoder + classification head | pointwise | 8194 config; card not stated | logit; sigmoid if normalize | FlagEmbedding section, commands for the LLM variants only | no | 2024-03-15 |
| 3 | Alibaba-NLP/gte-reranker-modernbert-base | 0.150 B | 0.60, F32 | apache-2.0 | encoder + classification head | pointwise | 8192 card | logit; ST applies "Softmax" | not shown | no | 2025-01-20 |
| 4 | mixedbread-ai/mxbai-rerank-base-v2 | 0.494 B | 0.99, F16 | apache-2.0 | Qwen2ForCausalLM; readout not stated | card shows pairs; listwise not stated | 32768 config; card "long-context" | not stated | not stated | no | 2025-03-03 |
| 5 | mixedbread-ai/mxbai-rerank-large-v2 | 1.544 B | 3.09, F16 | apache-2.0 | as 4 | as 4 | 32768 config | not stated | not stated | no | 2025-03-03 |
| 6 | jinaai/jina-reranker-v3 | 0.597 B | 1.19, BF16 | cc-by-nc-4.0 (non-commercial) | Qwen3-0.6B + MLP projector, last-token embeddings, joint context | listwise, up to 64 docs | 131K card | not stated | not stated | yes | 2025-09-18 |
| 7 | Qwen/Qwen3-Reranker-4B | 4.022 B | 8.04, BF16 | apache-2.0 | as 1 | pointwise | 32k card; 40960 config | softmax over no/yes | not stated | no | 2025-06-03 |
