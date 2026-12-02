# mb-ENV notes (2026-12-02)

## Built
- `research-tree/build/model2/image/wheels.lock`: hash lock of the 18 wheels (sha256 as the pypi.org JSON publishes; size per line), no mapie. `image/Dockerfile`: `FROM d2-embed-gpu:3`, `pip install --no-index --no-deps --require-hashes`.
- `d2-embed-gpu:4` (id b26151212552, 11.6 GB disk) built with `docker build --network none` (exit 0, log: `BUILD-LOG.txt`, "Successfully installed" 18 packages).
- `pyproject.toml`; `tools/run-in-image.mjs` (+ `.test.mjs`, 4 tests pass): runs one container, network fixed to none, through kit-queue lane.
- `tests/env/`: test_image_imports (34), test_wheel_lock (5), test_sqlite_fts5 (2), test_bf16_card (1).

## Test output (through the lane, network off, as printed)
- test_image_imports: `34 passed, 1 warning in 10.74s`; test_wheel_lock: `5 passed in 0.57s`; test_sqlite_fts5: `2 passed in 0.47s`; test_bf16_card (--gpus all): `1 passed in 9.34s`; node runner tests: 4 pass.
- Invariant shown failing once: a mapie line added to the lock -> `4 failed, 1 passed`; restored -> `5 passed`.

## Wheels
18 files in C:/research-runs/model2/wheels, total 64,233,683 bytes = approved; every size and sha256 equals the index's (hashes in `/research-runs/model2/hashes.txt`). One plain fetch of pyarrow timed out at 14.8 MB; refetched in 8 byte ranges, size and hash then matched. No mismatch.

## Weights: nomic-ai/CodeRankEmbed, pinned commit 3c4b60807d71f79b43f3c4363786d9493691f8b1
Total 547,945,013 bytes = approved. model.safetensors sha256 equals the hub's published LFS hash (827529bc...). Folder: C:/research-runs/model2/weights/CodeRankEmbed.
Second repository: NOT fetched. The pinned config.json auto_map has no `repo--` prefix, so its code is the two .py files in the same repository (already within the approved total); I grepped the two files for `nomic-ai` and found no reference to another repository. FRAMEWORKS.md's "fetched from another repository" is not borne out by this commit; the unit that first loads it must read that code first (not read by me beyond the grep; nothing loaded or run).

| file | bytes | sha256 |
|---|---|---|
| ./.gitattributes | 1519 | 11ad7efa24975ee4b0c3c3a38ed18737f0658a5f75a0a96787b576a78a023361 |
| ./1_Pooling/config.json | 296 | d02ebf56344d20f773449b15d0c10ee9a86a9178f3b3c9bfecb8b87d4350ce38 |
| ./README.md | 3096 | 69a6d76a2b533dd0f293b5d1b33a5b433201af38cf48c887b8ec795b641849a0 |
| ./config.json | 1525 | 5ff856a41d0f53ef2d74520627d464bd75c2efd8f26f381bd528654895c29b6c |
| ./config_sentence_transformers.json | 245 | 06bc4c2dc7098e98669beb67cf21dc1373e44a77c7eecdf70aad6585d87190cf |
| ./configuration_hf_nomic_bert.py | 1955 | 8632792e922e62ab1a6feaab15baf406e223c0547a21de23ab4f520b2b36d674 |
| ./model.safetensors | 546938168 | 827529bcd58aef0d9082e66eeff7e7d53a02f62bd005f841a26b3d3e2fb17ebe |
| ./modeling_hf_nomic_bert.py | 52571 | 502ccfb9c2d5dac976109ac2f04dc3125d8540329e5d4af92bc587d6dc65edcd |
| ./modules.json | 229 | 8f4b264b80206c830bebbdcae377e137925650a433b689343a63bdc9b3145460 |
| ./sentence_bert_config.json | 140 | d8ecbf1eb946d17aec64c83e6614e5ec1b19b62498cf72a4ed4ec882c86af07e |
| ./special_tokens_map.json | 695 | 5d5b662e421ea9fac075174bb0688ee0d9431699900b90662acd44b2a350503a |
| ./tokenizer.json | 711649 | 91f1def9b9391fdabe028cd3f3fcc4efd34e5d1f08c3bf2de513ebb5911a1854 |
| ./tokenizer_config.json | 1417 | 7809f768ee3614618b3f1b91dcbfab4f6a9d4b79fb1ad5d17feb65a7c1bb5b7a |
| ./vocab.txt | 231508 | 07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3 |

## Machine facts for the next wave's width
- `docker info`: Total Memory 15.18GiB, CPUs 24, 34 containers listed (6 running, the owner's).
- `docker stats --no-stream` (end): postiz 1.537GiB, temporal 247.4MiB, temporal-postgresql 109.7MiB, temporal-elasticsearch 762.5MiB, postiz-postgres 45.81MiB, postiz-redis 11.08MiB (limit 15.18GiB each). Together about 2.7 GiB.
- Host free memory: 13.1 GB before Docker started, 4.5 GB soon after (Docker/WSL up, downloads), 3.3 GB at the end.
- Free space on C:: 24 GB before the fetches, 22 GB after (above the 20 GB floor).
- Docker left up.

## Handed back / open
- The second model-code repository: see above (not needed by this pin; unit that loads it decides).
- Nothing else. No gate refused a call. The card test ran while the card was free.

DONE
