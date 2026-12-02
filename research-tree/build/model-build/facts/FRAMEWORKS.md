# Frameworks and weights: sizes and standing (read 2026-12-02)

Nothing installed, pulled or downloaded. Metadata only (PyPI JSON, pypistats, Hugging Face API, Docker Hub API), fetched with curl and a generic browser user agent; only public package and model names went out.

## Step 1. The image the build would extend

- Docker is not running (`docker images` failed: pipe dockerDesktopLinuxEngine missing). The freeze, Python, torch and CUDA could not be read from the image; `image-freeze.txt` next to this file holds a note saying so, not a freeze. I did not start Docker (not in the brief).
- From the record: `d2-embed-gpu:3` has torch 2.15.0+cu132 (CUDA 13.2) and transformers 5.24.0, card RTX 5070 (docs/program/hypotheses/one-model/counts/COUNT5.md line 26). Image size and Python version: not read. Sizes below are for CPython 3.12, linux x86_64 (manylinux), the smallest matching wheel (cp312, abi3 up to cp312, or py3-none-any).
- Consequence: "in the image" is known only for torch and transformers; for every other name it is "unknown", so the totals below are upper bounds (they count numpy, scipy, huggingface-hub and so on as missing). One container command (`pip list --format=freeze`, network off) would make them exact.

## Step 2. Libraries (latest stable on PyPI today)

Downloads = pypistats "last month". Missing dependencies = required, unconditional (no extra; markers evaluated for linux x86_64, Python 3.12), one level down, latest version's wheel, excluding torch and transformers (taken as present). Dependency version ranges were not checked against the latest version.

| name | latest, upload date | licence (PyPI) | wheel bytes | downloads last month | in the image? | missing required dependencies (bytes) |
|---|---|---|---|---|---|---|
| sentence-transformers | 6.3.0, 2026-11-11 | Apache-2.0 | 780,346 | 22,156,365 | unknown | tokenizers 3,396,193; huggingface-hub 863,578; numpy 15,720,599; scikit-learn 9,166,043; scipy 35,344,199; typing_extensions 45,571; tqdm 80,199 |
| transformers | 5.25.0, 2026-12-01 | Apache 2.0 License | 13,761,841 | 118,427,951 | yes (5.24.0) | - |
| accelerate | 1.16.0, 2026-11-16 | Apache | 389,390 | 24,766,920 | unknown | numpy 15,720,599; packaging 140,049; psutil 155,560; pyyaml 849,249; huggingface_hub 863,578; safetensors 516,040 |
| datasets | 5.2.0, 2026-11-09 | Apache 2.0 | 608,276 | 63,535,150 | unknown | filelock 244,905; numpy 15,720,599; pyarrow 55,043,763; dill 120,019; pandas 12,029,019; tqdm 80,199; xxhash 472,238; multiprocess 150,281; fsspec 221,738; huggingface-hub 863,578; packaging 140,049; pyyaml 849,249 |
| tokenizers | 0.23.3, 2026-10-09 | Apache Software License | 3,396,193 | 225,532,343 | unknown | huggingface-hub 863,578 |
| safetensors | 0.8.0, 2026-06-09 | Apache Software License | 516,040 | 92,861,578 | unknown | - |
| torch | 2.15.0, 2026-10-28 | Apache-2.0 AND Apache-2.0 WITH LLVM-exception AND BSD-2-Clause AND BSD-3-Clause AND BSL-1.0 AND ISC AND MIT AND Zlib | 539,172,785 | 55,386,950 | yes (2.15.0+cu132) | - |
| torch-geometric | 2.8.1, 2026-10-12 | MIT | 1,325,471 | 1,290,443 | unknown | aiohttp 279,517; fsspec 221,738; jinja2 134,899; numpy 15,720,599; psutil 155,560; pyparsing 126,420; requests 73,075; tqdm 80,199; xxhash 472,238 |
| lightgbm | 4.7.0, 2026-07-18 | see classifiers | 3,476,028 | 24,092,476 | unknown | narwhals 510,243; numpy 15,720,599; scipy 35,344,199 |
| scikit-learn | 1.9.1, 2026-09-10 | BSD-3-Clause | 9,166,043 | 224,200,832 | unknown | numpy 15,720,599; scipy 35,344,199; joblib 306,115; narwhals 510,243; threadpoolctl 32,091 |
| scipy | 1.18.1, 2026-08-21 | BSD License | 35,344,199 | 420,146,320 | unknown | numpy 15,720,599 |
| numpy | 2.5.5, 2026-11-15 | BSD-3-Clause AND 0BSD AND MIT AND Zlib AND CC0-1.0 | 15,720,599 | 1,144,180,575 | unknown | - |
| pandas | 3.1.2, 2026-11-30 | BSD-3-Clause | 12,029,019 | 710,774,716 | unknown | numpy 15,720,599; python-dateutil 92,853 |
| polars | 2.2.0, 2026-11-24 | MIT License | 1,031,193 | not read (429) | unknown | polars-runtime-32 52,143,061 |
| pyarrow | 26.0.1, 2026-11-03 | Apache-2.0 | 55,043,763 | 413,571,555 | unknown | - |
| duckdb | 2.0.1, 2026-11-20 | MIT License | 24,944,619 | 93,141,671 | unknown | - |
| mapie | 1.6.0, 2026-10-19 | BSD-3-Clause | 573,257 | 228,991 | unknown | numpy 15,720,599; scikit-learn 9,166,043; scipy 35,344,199 |
| tree-sitter | 0.27.0, 2026-11-23 | MIT License | 707,246 | 48,656,716 | unknown | - |
| tree-sitter-language-pack | 1.28.0, 2026-11-26 | MIT | 2,531,497 | 6,179,470 | unknown | tree-sitter 707,246 |
| pygit2 | 1.21.0, 2026-11-04 | GPLv2 with linking exception | 4,910,432 | 4,668,840 | unknown | cffi 221,822 |
| GitPython | 3.2.1, 2026-10-14 | BSD-3-Clause | 231,548 | 141,846,527 | unknown | gitdb 62,794 |
| dulwich | 1.2.22, 2026-11-25 | Apache-2.0 OR GPL-2.0-or-later | 763,583 | 53,740,476 | unknown | urllib3 135,717 |
| pytest | 9.2.0, 2026-10-27 | MIT | 411,776 | 994,448,822 | unknown | iniconfig 7,552; packaging 140,049; pluggy 27,082; pygments 1,250,147 |
| pytest-xdist | 3.8.0, 2025-07-01 | MIT | 46,396 | 223,547,927 | unknown | execnet 40,708; pytest 411,776 |
| hypothesis | 6.170.27, 2026-11-30 | MPL-2.0 | 1,171,650 | 74,893,816 | unknown | sortedcontainers 29,575 |
| ruff | 0.17.6, 2026-11-19 | MIT | 10,645,279 | 438,171,606 | unknown | - |
| lightning | 2.6.6, 2026-09-10 | Apache-2.0 | 849,265 | 4,660,568 | unknown | PyYAML 849,249; fsspec 221,738; lightning-utilities 31,906; packaging 140,049; torchmetrics 983,384; tqdm 80,199; typing-extensions 45,571; pytorch-lightning 853,045 |
| torchmetrics | 1.9.0, 2026-03-09 | Apache-2.0 | 983,384 | 13,094,898 | unknown | numpy 15,720,599; packaging 140,049; lightning-utilities 31,906 |
| ranx | 0.3.21, 2025-08-07 | MIT License | 99,340 | 195,048 | unknown | numpy 15,720,599; numba 3,890,001; pandas 12,029,019; tabulate 39,814; tqdm 80,199; scipy 35,344,199; ir-datasets 947,801; rich 310,654; orjson 130,612; lz4 1,368,249; cbor2 473,147; seaborn 294,914; fastparquet 2,042,509 |
| ir-measures | 0.4.3, 2025-11-25 | Apache Software License | 61,311 | 146,070 | unknown | pytrec-eval-terrier 304,737 |
| tensorboard | 2.21.0, 2026-06-29 | Apache 2.0 | 5,516,204 | 17,703,375 | unknown | absl-py 137,673; grpcio 7,390,409; markdown 119,551; numpy 15,720,599; packaging 140,049; pillow 7,144,542; protobuf 179,806; setuptools 876,263; tensorboard-data-server 2,356; werkzeug 228,700 |
| hydra-core | 1.3.8, 2026-10-25 | MIT | 168,949 | 17,528,058 | unknown | omegaconf 254,152; antlr4-python3-runtime 144,462; packaging 140,049 |
| pydantic | 2.14.4, 2026-11-19 | MIT | 494,865 | 1,201,926,295 | unknown | annotated-types 13,427; pydantic-core 2,264,846; typing-extensions 45,571; typing-inspection 14,874 |
| typer | 0.29.3, 2026-11-26 | MIT | 121,082 | 309,577,914 | unknown | pydantic 494,865; shellingham 9,755; rich 310,654; annotated-doc 5,286 |
| tqdm | 4.70.1, 2026-09-11 | MPL-2.0 AND MIT | 80,199 | 500,892,515 | unknown | - |
| nvidia-ml-py | 13.615.71, 2026-09-25 | BSD | 58,132 | 16,093,346 | unknown | - |
| flash-attn | 2.8.3.post2, 2026-10-14 | BSD License | none (no wheel for cp312 manylinux x86_64) | 272,421 | unknown | einops 65,638 |
| optuna | 5.1.0, 2026-11-16 | MIT License | 442,816 | 14,454,141 | unknown | alembic 270,355; colorlog 12,239; numpy 15,720,599; packaging 140,049; sqlalchemy 2,071,860; tqdm 80,199; PyYAML 849,249 |
| bm25s | 0.3.17, 2026-11-27 | MIT License | 76,467 | 1,698,483 | unknown | numpy 15,720,599 |
| rank-bm25 | 0.2.2, 2022-02-16 | Apache2.0 | 8,584 | 9,684,778 | unknown | numpy 15,720,599 |
| zstandard | 0.25.0, 2025-09-14 | BSD-3-Clause | 5,546,993 | 192,765,351 | unknown | - |
| psutil | 7.2.2, 2026-01-28 | BSD-3-Clause | 155,560 | 403,483,668 | unknown | - |
| uv | 0.13.11, 2026-12-01 | MIT OR Apache-2.0 | 17,732,955 | 203,656,042 | unknown | - |

Notes: polars downloads "not read" (pypistats answered 429 on four tries). lightgbm: the PyPI licence field is empty; the project LICENSE file is MIT (library-facts.md). flash-attn: no wheel on PyPI for this platform (source only: it would compile against the CUDA toolkit, which a runtime base image lacks); its dependency einops is counted, the package itself is not. polars needs polars-runtime-32 (the engine, 52,143,061). Old uploads: rank-bm25 2022-02-16, ranx 2025-08-07.

## Missing from the image: total bytes (upper bound; image contents unknown)

- (a) sentence-transformers, torch-geometric, lightgbm, pyarrow, mapie, tree-sitter, tree-sitter-language-pack, pygit2, pytest, hypothesis, datasets, accelerate, with their missing dependencies (39 distinct wheels, shared ones counted once): **154,104,944 bytes**.
- (b) every listed name with dependencies (98 distinct wheels; flash-attn itself excluded as it has no wheel; torch and transformers excluded as in the image): **308,634,831 bytes**.
- (c) set (a) after removing names already in the image: torch and transformers are the only names known to be in the image and neither is in set (a), so (c) = **154,104,944 bytes** until the freeze is read. Largest parts of (a): pyarrow 55,043,763; scipy 35,344,199; numpy 15,720,599; pandas 12,029,019; scikit-learn 9,166,043.

## Step 3. Model weights (Hugging Face API, blobs=true)

| id | weight bytes | whole repo bytes | licence | last modified | remote code | copy on this PC |
|---|---|---|---|---|---|---|
| nomic-ai/CodeRankEmbed | 546,938,168 (model.safetensors) | 547,945,013 | mit | 2025-06-24 | yes: custom_code tag; auto_map AutoConfig and AutoModel point to configuration_hf_nomic_bert and modeling_hf_nomic_bert (code fetched from another repository at load) | no |
| Alibaba-NLP/gte-modernbert-base | 298,041,568 safetensors (a further 298,046,586 as pytorch_model.bin) | 2,526,357,715 (includes onnx variants) | apache-2.0 | 2025-07-04 | no (no auto_map) | no |
| Alibaba-NLP/gte-reranker-modernbert-base | 598,436,708 | 2,535,494,661 (includes onnx) | apache-2.0 | 2025-07-04 | no | yes: C:/research-runs/2026-12-01-reader-speed/models/gte-reranker-modernbert-base, 602,043,265 bytes |
| Qwen/Qwen3-Reranker-0.6B | 1,191,588,280 | 1,207,488,344 | apache-2.0 | 2026-04-16 | no | yes: C:/research-runs/2026-12-01-reader-speed/models/qwen3-reranker-0.6b, 1,207,471,008 bytes |
| Qwen/Qwen3-Embedding-0.6B | 1,191,586,416 | 1,207,489,041 | apache-2.0 | 2026-04-20 | no | no |
| Qwen/Qwen3-Reranker-8B | 16,377,142,272 (5 shards) | 16,393,071,729 | apache-2.0 | 2026-04-16 | no | no |
| nomic-ai/CodeRankLLM | 15,225,551,800 (4 shards) | 15,237,073,107 | mit | 2025-06-24 | no | no |

None of the seven is gated. Local search: C:/research-runs/ holds only the two copies above (the only .safetensors files there; COUNT5.md names that folder; research-tree/build/improve/ names no weight folder on this PC, only a pod path s:/models). The Hugging Face cache in the user profile holds two whisper models, none of the seven. The folder C:/research-runs/2026-12-01-reader-speed/parts holds leftover byte-range parts of the joined downloads.

## Step 4. Base image for the pod (Docker Hub API, compressed bytes, amd64)

- pytorch/pytorch **2.15.0-cuda13.2-cudnn9-runtime: 3,290,864,099** (updated 2026-10-28). Other tags of that torch version: 2.15.0-cuda13.2-cudnn9-devel 13,846,238,832; 2.15.0-cuda13.4-cudnn9-runtime 3,344,048,772; 2.15.0-cuda13.4-cudnn9-devel 14,078,850,805. It already holds torch, so it is the base to extend.
- nvidia/cuda (no torch): 13.2.1-runtime-ubuntu24.04 1,480,420,257; 13.2.1-cudnn-runtime-ubuntu24.04 1,847,387,684; 13.2.1-runtime-ubuntu22.04 1,480,524,063; 13.2.1-base-amzn2023 330,119,837. No 13.2.0 tag was in the returned page (13.2.1 only). On this base the torch cu132 wheel (539,172,785 bytes plus the NVIDIA wheels) would be added.
- Base of the existing image: no Dockerfile for `d2-embed-gpu` is in the repository (grep). The nearest recipe is recovered/hb/graph2/wider/embeddings/image-gpu/Dockerfile: `graphtest-kge-gpu:1` = `graphtest:1` + PyKEEN 1.11.1 + PyTorch 2.15.0+cu132 in a venv at /opt/kge, built offline from hash-checked wheels. Whether d2-embed-gpu descends from it: not known.

## Step 5. Against docs/program/hypotheses/one-model/facts/library-facts.md (collected 2026-11-30)

Compared: tree-sitter 0.27.0, tree-sitter-language-pack 1.28.0, bm25s 0.3.17, lightgbm 4.7.0, sentence-transformers 6.3.0, transformers, torch 2.15.0, pygit2 1.21.0, scikit-learn 1.9.1, mapie 1.6.0.
- Differs: transformers 5.24.1 (2026-11-24) in the record, **5.25.0 (2026-12-01)** today. The image has 5.24.0.
- Licences: all as recorded (lightgbm: PyPI field empty, the record already says so).
- Not compared (not in the record): the other 32 names.

DONE
