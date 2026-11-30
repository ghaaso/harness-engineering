# Count 5. How fast do the two candidate readers read on the 12 GB card? (run 2026-12-01)

Script `count5.py`, output `count5.json`. Run folder (outside every repository): `C:/research-runs/2026-12-01-reader-speed/`.
Speed only: no score was checked against any truth, nothing was trained.

## What was downloaded (only the two public model ids went into any request)

All sizes equal the hub's listing. Hashes: SHA-256 of every file the listing gives an `lfs.oid` for, matched.

| Model | File | Size (bytes) | Hash |
|---|---|---|---|
| Qwen/Qwen3-Reranker-0.6B | model.safetensors | 1,191,588,280 | matched (27cd75a4...) |
| | tokenizer.json | 11,422,654 | matched (aeb13307...) |
| | config.json, generation_config.json, chat_template.jinja, merges.txt, tokenizer_config.json, vocab.json | size matches the listing | the listing gives no hash |
| Alibaba-NLP/gte-reranker-modernbert-base | model.safetensors | 598,436,708 | matched (13c533d9...) |
| | config.json, tokenizer.json, tokenizer_config.json, special_tokens_map.json | size matches the listing | the listing gives no hash |

Not taken: README, onnx, sentence-transformers files. Files that do not exist in a repository (added_tokens.json, vocab/merges for gte) were not there.

What did not go smoothly: the single connection reset and later stalled; the weights were finished by parallel byte ranges (the last
part of each) and joined, then checked as above. The Qwen merges.txt was cut by a killed download once and fetched again before checking.
Nothing was installed or pulled.

## Versions

torch 2.15.0+cu132, transformers 5.24.0, card NVIDIA GeForce RTX 5070 (12,199 MiB). Image `d2-embed-gpu:3`, network off. Both architectures loaded
(`local_files_only=True`, `trust_remote_code=False`, safetensors, fp16). Weights in memory: Qwen3 1,136 MiB, gte 295 MiB.

## What else was on the card

At the start of the run 11,017 MiB of the 12,199 MiB were free, so about 1.2 GB was held by other processes (the host's own desktop and apps;
`nvidia-smi` showed no compute job above 2 GB before either run). Nothing else was started or stopped by this run. The card was idle (0 %
utilisation) before the run; other graphics users may still have taken some time, which is not measured.

## Results (128 pairs, fp16, no gradients, median of 3 passes, 2 warm-up batches)

Tokens a second counts every token in a sequence (all sequences are exactly the stated length, so there is no padding).

| Model | Input tokens | Batch | Tokens/s | Seconds per 64,000 tokens | Peak memory (MiB) |
|---|---|---|---|---|---|
| Qwen3-Reranker-0.6B | 700 | 8 | **34,628** | 1.85 | 1,895 |
| | 700 | 16 | 32,721 | 1.96 | 2,654 |
| | 700 | 32 | 32,167 | 1.99 | 4,171 |
| | 700 | 64 | 32,160 | 1.99 | 7,177 |
| | 350 | 8 | **39,800** | 1.61 | 1,529 |
| | 350 | 16 | 38,554 | 1.66 | 1,895 |
| | 350 | 32 | 34,621 | 1.85 | 2,654 |
| | 350 | 64 | 33,131 | 1.93 | 4,171 |
| gte-reranker-modernbert-base | 700 | 8 | **107,943** | 0.59 | 422 |
| | 700 | 16 | 103,477 | 0.62 | 550 |
| | 700 | 32 | 104,898 | 0.61 | 804 |
| | 700 | 64 | 104,538 | 0.61 | 1,315 |
| | 350 | 8 | 109,068 | 0.59 | 371 |
| | 350 | 16 | 107,242 | 0.60 | 420 |
| | 350 | 32 | 105,634 | 0.61 | 546 |
| | 350 | 64 | **113,071** | 0.57 | 797 |

No out-of-memory at any setting. Best batch (bold): Qwen3 batch 8 at both lengths; gte batch 8 at 700 and batch 64 at 350. The gte
figures vary by a few percent between batch sizes (within what repeat noise would give; the three repeats of one setting agree to about 1 %).

## Both models loaded together

Weights 1,432 MiB; peak allocated 2,190 MiB over one timed pass of each at batch 8; the card had 8,587 MiB free afterwards. One timed pass of each
(run one after the other, not at the same time): Qwen3 37,752 tokens/s, gte 120,284 tokens/s. They fit together with a wide margin.

## Ratio and shortlist (700-token inputs, each at its best batch size)

- gte 107,943 / Qwen3 34,628 = **3.12 times**.
- Shortlist readable in 2 s = 2 x tokens/s / 700: Qwen3 **98.9 spans** (about 99), gte **308 spans**.

## Verdict by the fixed rule

The small reader reads 3.12 times what the 0.6 B reads, which is 2.5 times or more: it can read about 200 files (and more, about 300) in
the time, where count 4 found 87 to 99 % of right files, and **it becomes the first choice for the reader** on speed.

## What is not as the rules say, and what was not tested

- Qwen3 inputs: the card's template (76 tokens) is inside the 700, so the code part is 424 tokens (174 at 350), not 500; the question is
  200 (100 at 350). gte: question 200 (100), code 497 (247), 3 special tokens. Total length is exact for all.
- Qwen3 was run through `model.model` plus `lm_head` on the last position only (the logits of "no" and "yes" of the last token, softmax over the two),
  not through the full `logits` of the card's code, which would hold 151k-wide logits for every position; the result is the same number, the memory
  and time of the full-logits form are not measured. Left padding is set but never acts, since all sequences in a set have equal length.
- `torch_dtype` is deprecated in transformers 5.24 (a warning, worked). The gte sequences were built by hand (CLS, question, SEP, code, SEP) because
  this tokenizer class has no `build_inputs_with_special_tokens`.
- The first attempt ran Qwen3 fully and stopped at the gte input builder (log kept as `run-attempt1-qwen-only.log` in the run folder's `out/`);
  the figures above are from the second, complete run. Its Qwen3 numbers differ from the first attempt's by a few percent (batch 8: 37,341
  against 34,628 tokens/s), so Qwen3's repeat noise between runs is of that size; the ratio stays above 2.5 in either.
- Not tested: scores' quality, the sdpa versus flash attention choice (defaults were used), inputs of other lengths, a loaded card (the desktop
  held about 1.2 GB), real source files as pairs (only their token length was used, from 37 `.mjs` files of 786,591 characters), the two models
  running at the same moment.
