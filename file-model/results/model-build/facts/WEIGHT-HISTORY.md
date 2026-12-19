# Weight-file history of the three models and their bases (collected 2026-12-02)

Method: `curl --ssl-no-revoke` to the hub's public JSON, generic client name, public model names only, no weights downloaded. `/api/models/<id>/tree/main?recursive=true&expand=true` gives, for each file now on main, the last commit that touched it. `/api/models/<id>/commits/main` lists all commits (title and date only; it gives no file list). So a file's row is its LAST change; an earlier version overwritten later would not show as its own row. Commit URL form: https://huggingface.co/<id>/commit/<full id>.

| model | weight file | commit date | commit title | URL (short id) |
|---|---|---|---|---|
| nomic-ai/CodeRankEmbed | model.safetensors | 2024-11-03 | Upload folder using huggingface_hub | .../nomic-ai/CodeRankEmbed/commit/236e7f02 |
| Snowflake/snowflake-arctic-embed-m-long | model.safetensors | 2024-04-15 | Upload 6 files | .../Snowflake/snowflake-arctic-embed-m-long/commit/0a632594 |
| Snowflake/snowflake-arctic-embed-m-long | onnx/model.onnx, model_bnb4, model_fp16, model_int8, model_q4, model_quantized, model_uint8 (.onnx) | 2024-04-16 | Upload ONNX weights (#4) | .../Snowflake/snowflake-arctic-embed-m-long/commit/035b4327 |
| nomic-ai/nomic-embed-text-v1-unsupervised | pytorch_model.bin | 2024-01-15 | Upload model | .../nomic-ai/nomic-embed-text-v1-unsupervised/commit/71f4cb96 |
| nomic-ai/nomic-embed-text-v1-unsupervised | onnx/model.onnx, onnx/model_quantized.onnx | 2024-02-01 | Upload folder using huggingface_hub (#1) | .../nomic-ai/nomic-embed-text-v1-unsupervised/commit/5919d1f0 |
| nomic-ai/nomic-bert-2048 | pytorch_model.bin | 2024-01-04 (file date; hub repo's first dated commit 2024-01-31) | Upload NomicBertForPreTraining | .../nomic-ai/nomic-bert-2048/commit/3e386a90 |
| nomic-ai/nomic-bert-2048 | model.safetensors | 2024-02-02 | Adding `safetensors` variant of this model (#1) | .../nomic-ai/nomic-bert-2048/commit/d12d71b3 |
| Alibaba-NLP/gte-reranker-modernbert-base | model.safetensors | 2025-01-20 | Upload model.safetensors | .../Alibaba-NLP/gte-reranker-modernbert-base/commit/b6cc2b0a |
| Alibaba-NLP/gte-reranker-modernbert-base | onnx/ model, bnb4, fp16, int8, q4, q4f16, quantized, uint8 | 2025-01-22 | Upload reranker ONNX weights (#4) | .../Alibaba-NLP/gte-reranker-modernbert-base/commit/1299fb80 |
| answerdotai/ModernBERT-base | model.safetensors, pytorch_model.bin | 2024-12-17 | Purge duplicate "decoder.weight", rely on tied weights instead | .../answerdotai/ModernBERT-base/commit/c0e44438 |
| answerdotai/ModernBERT-base | onnx/ (8 files, as above) | 2024-12-19 | Upload ONNX weights (#1) | .../answerdotai/ModernBERT-base/commit/6d469809 |
| Qwen/Qwen3-Reranker-0.6B | model.safetensors | 2025-05-29 | Upload folder using huggingface_hub | .../Qwen/Qwen3-Reranker-0.6B/commit/c97ad572 |
| Qwen/Qwen3-0.6B-Base | model.safetensors | 2025-04-28 | Upload folder using huggingface_hub | .../Qwen/Qwen3-0.6B-Base/commit/da05741f |

Commits after creation that touch no weight file (by what the tree shows): CodeRankEmbed 2025-06-24 "add citation", 2025-03-03, 2025-01-15 (license), README edits; Qwen3-Reranker 2026-04-16 "Integrate with Sentence Transformers v5.4 (#24)", 2025-06-09 "update model type and add paper link (#5)", 2025-06-05 README/token-file deletions; gte-reranker 2025-07-04 (TEI tag), 2025-04-03 (metadata), 2025-01-24; Qwen3-0.6B-Base 2025-07-26 LICENSE.

## Latest weight change per model (chain included)

- CodeRankEmbed chain: 2024-11-03 (CodeRankEmbed itself; bases 2024-04-16, 2024-02-01, 2024-02-02). CUTOFFS.md used 2024-11-03. Not after.
- gte-reranker chain: 2025-01-22 (ONNX conversions; safetensors 2025-01-20; ModernBERT 2024-12-19). CUTOFFS.md used 2025-01-20. Two days later, from ONNX exports only; the same weights in another format.
- Qwen3-Reranker chain: 2025-05-29 (reranker safetensors; base 2025-04-28). CUTOFFS.md used 2025-05-29. Not after.

## Is 2025-06-11 still an upper bound for all three? Yes.

Latest weight change in any chain is 2025-05-29, before 2025-06-11. The later hub edits (2025-06-24, 2025-07-04, 2025-07-26, 2026-04-16) touched no weight file as far as the tree shows.

## Not reached
- Commits give no file lists, so a weight file overwritten twice shows only its last change; titles of the in-between commits carry no sign of that (Arctic "Upload 2 files" 2024-04-15 and nomic-embed "Upload folder ..." 2024-02-01 were not opened; both predate the bound anyway).
- Deleted weight files are invisible in the current tree.
- Branches other than main and pull-request refs were not listed.
- Weight contents were not hashed; "changed" means a commit touched the file.

DONE
