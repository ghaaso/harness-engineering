# Image list: d2-embed-gpu:3 and the exact install list (read 2026-12-02)

Nothing pulled, built or installed. Every container ran with `--network none` (one with `--gpus all`) and `--rm`. Wheel data: public PyPI JSON (`https://pypi.org/pypi/<name>/<version>/json`), package names only. No gate refused a call.

Engine: it was down (`docker version` failed on the pipe dockerDesktopLinuxEngine). Starting Docker Desktop (`Start-Process "C:\Program Files\Docker\Docker\Docker Desktop.exe"`) was enough; the engine answered at the first poll (Server 29.9.2). The stale-socket note was not needed.

## Checks

| Check | Command (inside `docker run --rm --network none --entrypoint ... d2-embed-gpu:3`) | Output |
|---|---|---|
| Python | `python --version` | `Python 3.11.2` |
| git | `git --version` | `git version 2.39.5` |
| git as OS package | `dpkg -l git` | `ii  git  1:2.39.5-0+deb12u3 amd64` |
| OS release | `cat /etc/os-release` | `PRETTY_NAME="Debian GNU/Linux 12 (bookworm)"` |
| sqlite3 version | `sqlite3.sqlite_version` | `sqlite 3.40.1` |
| FTS5 | `create virtual table t using fts5(a)` in `:memory:` | `fts5 ok` |
| torch | `torch.__version__`, `torch.version.cuda` | `2.15.0+cu132 13.2` |
| GPU | `--gpus all`, `torch.cuda.is_available()` | `True` |
| tree-sitter grammars | `pip list` | tree-sitter 0.27.0, tree-sitter-javascript 0.25.0, tree-sitter-python 0.25.0, tree-sitter-typescript 0.23.2 (no language pack) |
| Image sizes | `docker images` | d2-embed-gpu:3 5e6d62c7e5c5, 11.1 GB disk usage, 3.66 GB content (:1 and :2 each 10.8 GB / 3.56 GB) |
| Free space C: | `df -h /c` | `C: 931G total, 889G used, 42G free, 96%` |
| Docker disk file | `ls -l .../Docker/wsl/disk/docker_data.vhdx` | 148,796,080,128 bytes |
| Docker usage | `docker system df` | Images 37, 35.86 GB; Volumes 91, 34.23 GB (28.44 GB reclaimable); Build cache 27.77 GB |

## In the image (pip list --format=freeze, Python 3.11.2)

Libraries that matter for the build:

| Package | Version |
|---|---|
| torch | 2.15.0+cu132 |
| transformers | 5.24.0 |
| sentence-transformers | 6.3.0 |
| accelerate | 1.16.0 |
| tokenizers | 0.23.3 |
| safetensors | 0.8.0 |
| huggingface_hub | 2.4.0 |
| numpy | 2.4.6 |
| scipy | 1.17.1 |
| scikit-learn | 1.9.1 |
| lightgbm | 4.7.0 |
| pandas | 3.1.1 |
| tree-sitter | 0.27.0 |
| tree-sitter-python / -javascript / -typescript | 0.25.0 / 0.25.0 / 0.23.2 |
| fsspec | 2026.9.0 |
| Jinja2 | 3.1.6 |
| psutil | 7.2.2 |
| requests | 2.34.2 |
| tqdm | 4.70.1 |
| packaging | 26.3 |
| Pygments | 2.21.0 |
| typing_extensions | 4.16.0 |
| idna | 3.20 |
| optuna | 5.0.0 |
| pykeen | 1.11.1 |
| peft | 0.22.0 |
| bitsandbytes | 0.50.2 |
| networkx | 3.6.1 |
| pip | 23.0.1 |

The rest of the freeze (all 120 lines, as printed): accelerate==1.16.0, alembic==1.20.1, annotated-doc==0.0.7, annotated-types==0.8.0, anyio==4.16.0, backports.zstd==1.8.0, bitsandbytes==0.50.2, certifi==2026.10.23, charset-normalizer==3.5.2, class-resolver==0.8.2, click==8.5.1, click-default-group==1.2.4, cloudpickle==3.1.2, colorlog==6.12.0, cuda-bindings==13.5.0, cuda-pathfinder==1.9.0, cuda-toolkit==13.2.2, dataclasses-json==0.6.7, docdata==0.0.5, einops==0.8.2, filelock==4.2.10, fsspec==2026.9.0, h11==0.16.0, hf-xet==1.8.0, httpcore2==2.16.2, httpx2==2.16.2, huggingface_hub==2.4.0, idna==3.20, Jinja2==3.1.6, joblib==1.6.0, lightgbm==4.7.0, Mako==1.4.3, markdown-it-py==4.3.0, MarkupSafe==3.0.4, marshmallow==3.26.2, mdurl==0.1.2, more-click==0.1.3, more-itertools==11.2.1, mpmath==1.3.0, mypy_extensions==1.2.0, narwhals==2.28.0, networkx==3.6.1, numpy==2.4.6, the nvidia-* wheels (cublas 13.4.1.3, cuda-cccl 13.3.5.0.6, cuda-cupti/nvrtc/runtime 13.2.86, cudnn-cu13 9.26.0.51, cufft 12.2.0.57, cufile 1.17.1.22, cusolver 12.2.0.11, cusparse 12.7.10.12, cusparselt-cu13 0.8.1, nccl-cu13 2.30.7, nvjitlink 13.5.37, nvshmem-cu13 3.7.2, nvtx 13.2.86), optuna==5.0.0, packaging==26.3, pandas==3.1.1, peft==0.22.0, pip==23.0.1, psutil==7.2.2, pydantic==2.14.4, pydantic_core==2.50.5, Pygments==2.21.0, pykeen==1.11.1, pystow==0.10.3, python-dateutil==4.0.0, PyYAML==6.0.3, regex==2026.11.19, requests==2.34.2, rich==15.0.0, safetensors==0.8.0, scikit-learn==1.9.1, scipy==1.17.1, sentence-transformers==6.3.0, setuptools==84.2.1, shellingham==1.5.4, SQLAlchemy==2.1.8, sympy==1.14.0, tabulate==0.10.0, threadpoolctl==3.8.0, tokenizers==0.23.3, torch==2.15.0+cu132, torch_max_mem==0.1.6, torch-ppr==0.0.8, tqdm==4.70.1, transformers==5.24.0, tree-sitter==0.27.0, tree-sitter-javascript==0.25.0, tree-sitter-python==0.25.0, tree-sitter-typescript==0.23.2, triton==3.9.0, truststore==0.10.5, typer==0.29.2, typing_extensions==4.16.0, typing-inspect==0.9.0, typing-inspection==0.4.5, tzdata==2026.6, urllib3==2.8.0.

## ORCH section 4: present or absent

| Library (ORCH 4) | Status |
|---|---|
| PyTorch Geometric 2.8.1 | absent |
| its dependencies: fsspec, jinja2, numpy, psutil, requests, tqdm | present |
| its dependencies: aiohttp, pyparsing, xxhash | absent |
| aiohttp's dependencies: aiohappyeyeballs, aiosignal, attrs, frozenlist, multidict, propcache, yarl (typing_extensions, idna present) | absent |
| tree-sitter-language-pack 1.28.0 | absent (tree-sitter 0.27.0 present) |
| MAPIE 1.6.0 | absent (numpy, scikit-learn, scipy present) |
| hypothesis 6.170.27 | absent; needs sortedcontainers (absent) |
| pytest 9.2.0 | absent; needs iniconfig, pluggy (absent); packaging, pygments present |
| pyarrow 26.0.1 | absent (no dependencies) |
| git | present (2.39.5, Debian package); nothing to install |

## Install list

Target: CPython 3.11 (cp311), linux x86_64, glibc of Debian 12 (2.36). Where a package has both a pure-Python and a compiled cp311 wheel, the compiled one is listed (what pip chooses). Dependencies were read from each package's `requires_dist` (no extras, markers for Python 3.11 linux). Versions: those FRAMEWORKS.md names for the six; the latest on the index today for the small dependencies. The dependency ranges were checked against the image's versions only by reading them (numpy, scipy, scikit-learn, fsspec, psutil and so on satisfy the stated lower bounds); no resolver was run.

In install order (dependencies first):

| # | Package | Version | File | Bytes | Source URL |
|---|---|---|---|---|---|
| 1 | sortedcontainers | 2.4.0 | sortedcontainers-2.4.0-py2.py3-none-any.whl | 29,575 | https://files.pythonhosted.org/packages/32/46/9cb0e58b2deb7f82b84065f37f3bffeb12413f947f9388e4cac22c4621ce/sortedcontainers-2.4.0-py2.py3-none-any.whl |
| 2 | iniconfig | 2.3.1 | iniconfig-2.3.1-py3-none-any.whl | 7,552 | https://files.pythonhosted.org/packages/56/43/4ca9e49d27a1fcf6bece6f6aec0ea46bb9112489b93d4b688fb415457bdb/iniconfig-2.3.1-py3-none-any.whl |
| 3 | pluggy | 1.7.0 | pluggy-1.7.0-py3-none-any.whl | 27,082 | https://files.pythonhosted.org/packages/40/9e/2b38731e0fc536806f16490e1a12d7f0dc2a1235aa8cc07bcc75416a7daa/pluggy-1.7.0-py3-none-any.whl |
| 4 | pytest | 9.2.0 | pytest-9.2.0-py3-none-any.whl | 411,776 | https://files.pythonhosted.org/packages/51/39/1f5d8c8877a0fa327db959c19341d4be61660de1ab6b7391f9eb805bcd67/pytest-9.2.0-py3-none-any.whl |
| 5 | hypothesis | 6.170.27 | hypothesis-6.170.27-cp311-abi3-manylinux2014_x86_64.manylinux_2_17_x86_64.whl | 1,172,019 | https://files.pythonhosted.org/packages/bb/96/dcdda39b7518a23eaf2ed248abbf90a39a02f96c381ec9edec6c8ac4ec62/hypothesis-6.170.27-cp311-abi3-manylinux2014_x86_64.manylinux_2_17_x86_64.whl |
| 6 | pyarrow | 26.0.1 | pyarrow-26.0.1-cp311-cp311-manylinux_2_28_x86_64.whl | 55,016,622 | https://files.pythonhosted.org/packages/e6/87/6bf528898ef82dc3e8d762cbec7b42ae127a543895cc78c5df26a1f497f5/pyarrow-26.0.1-cp311-cp311-manylinux_2_28_x86_64.whl |
| 7 | mapie | 1.6.0 | mapie-1.6.0-py3-none-any.whl | 573,257 | https://files.pythonhosted.org/packages/67/d2/c2a652d10310b8e10731bcff875d0dd1b2fe1e682e73579ef33f428ad6ba/mapie-1.6.0-py3-none-any.whl |
| 8 | tree-sitter-language-pack | 1.28.0 | tree_sitter_language_pack-1.28.0-cp311-abi3-manylinux_2_34_x86_64.whl | 2,531,497 | https://files.pythonhosted.org/packages/4e/db/dcf96308a2359156b0ffbdfc1500bf80ee63f167eed392b78ef49adc534c/tree_sitter_language_pack-1.28.0-cp311-abi3-manylinux_2_34_x86_64.whl |
| 9 | pyparsing | 3.3.3 | pyparsing-3.3.3-py3-none-any.whl | 126,420 | https://files.pythonhosted.org/packages/38/bb/d215ee7c73b61497b28a5503f9f53523f294fcc936762b7caf90e0c1c2b5/pyparsing-3.3.3-py3-none-any.whl |
| 10 | xxhash | 4.1.0 | xxhash-4.1.0-cp311-cp311-manylinux2014_x86_64.manylinux_2_17_x86_64.manylinux_2_28_x86_64.whl | 471,448 | https://files.pythonhosted.org/packages/b6/4f/5b195a79fafb6e9ab8e95229cc5346572a6cc40d6d6ed9227183a25315ea/xxhash-4.1.0-cp311-cp311-manylinux2014_x86_64.manylinux_2_17_x86_64.manylinux_2_28_x86_64.whl |
| 11 | aiohappyeyeballs | 2.7.1 | aiohappyeyeballs-2.7.1-py3-none-any.whl | 15,038 | https://files.pythonhosted.org/packages/71/43/1947f06babed6b3f1d7f38b0c767f52df66bfb2bc10b468c4a7de9eceff2/aiohappyeyeballs-2.7.1-py3-none-any.whl |
| 12 | attrs | 26.1.0 | attrs-26.1.0-py3-none-any.whl | 67,548 | https://files.pythonhosted.org/packages/64/b4/17d4b0b2a2dc85a6df63d1157e028ed19f90d4cd97c36717afef2bc2f395/attrs-26.1.0-py3-none-any.whl |
| 13 | frozenlist | 1.8.0 | frozenlist-1.8.0-cp311-cp311-manylinux1_x86_64.manylinux_2_28_x86_64.manylinux_2_5_x86_64.whl | 231,067 | https://files.pythonhosted.org/packages/11/b1/71a477adc7c36e5fb628245dfbdea2166feae310757dea848d02bd0689fd/frozenlist-1.8.0-cp311-cp311-manylinux1_x86_64.manylinux_2_28_x86_64.manylinux_2_5_x86_64.whl |
| 14 | aiosignal | 1.4.0 | aiosignal-1.4.0-py3-none-any.whl | 7,490 | https://files.pythonhosted.org/packages/fb/76/641ae371508676492379f16e2fa48f4e2c11741bd63c48be4b12a6b09cba/aiosignal-1.4.0-py3-none-any.whl |
| 15 | multidict | 7.2.1 | multidict-7.2.1-cp311-cp311-manylinux2014_x86_64.manylinux_2_17_x86_64.manylinux_2_28_x86_64.whl | 510,054 | https://files.pythonhosted.org/packages/d0/38/b8403d97ae5273002fa664c3c440c5cc186082fa0ba20fcc93885d13a686/multidict-7.2.1-cp311-cp311-manylinux2014_x86_64.manylinux_2_17_x86_64.manylinux_2_28_x86_64.whl |
| 16 | propcache | 0.5.4 | propcache-0.5.4-cp311-cp311-manylinux2014_x86_64.manylinux_2_17_x86_64.manylinux_2_28_x86_64.whl | 235,381 | https://files.pythonhosted.org/packages/c7/06/519a5ebb48b6f94beb48396e55c905f12246a25c3a3608a7ec7bceabf50e/propcache-0.5.4-cp311-cp311-manylinux2014_x86_64.manylinux_2_17_x86_64.manylinux_2_28_x86_64.whl |
| 17 | yarl | 1.25.1 | yarl-1.25.1-cp311-cp311-manylinux2014_x86_64.manylinux_2_17_x86_64.manylinux_2_28_x86_64.whl | 117,728 | https://files.pythonhosted.org/packages/95/0c/a71501bbc1a674ff72c4d6c2b75f4d9a5af819f5244c3a7558080a8802c5/yarl-1.25.1-cp311-cp311-manylinux2014_x86_64.manylinux_2_17_x86_64.manylinux_2_28_x86_64.whl |
| 18 | aiohttp | 3.14.5 | aiohttp-3.14.5-cp311-cp311-manylinux2014_x86_64.manylinux_2_17_x86_64.manylinux_2_28_x86_64.whl | 1,929,915 | https://files.pythonhosted.org/packages/42/74/2a2b22953de15c6c8a80debf26db3047e4e8a5a5db6dd7c2c6c01eec0605/aiohttp-3.14.5-cp311-cp311-manylinux2014_x86_64.manylinux_2_17_x86_64.manylinux_2_28_x86_64.whl |
| 19 | torch-geometric | 2.8.1 | torch_geometric-2.8.1-py3-none-any.whl | 1,325,471 | https://files.pythonhosted.org/packages/7c/24/486ae77b41d129b6a5035dd9f028141ec8d520c210a0c3fb803434f18b5f/torch_geometric-2.8.1-py3-none-any.whl |

Git: present in the image, so no OS package to install.

## Total

| Item | Bytes |
|---|---|
| 19 wheels above | **64,806,940** |
| OS packages (git) | 0 |
| Total to install | **64,806,940** |

Notes:
- ORCH section 4 caps item 1 at 63,899,905 bytes ("the six with every first-level dependency counted as absent"). The exact total is 906,035 bytes higher, because the image is Python 3.11 and aiohttp's seven dependencies (not counted there) are absent. If pure-Python fallback wheels were taken for aiohttp, frozenlist, multidict, propcache and yarl (they exist), the total would be 62,183,821; the list above uses the compiled wheels pip would choose.
- Not run: a dependency resolver, and an install. torch-geometric is the pure-Python package; its optional compiled extensions (torch-scatter and so on) are not required by 2.8.1 and not listed.
- The FRAMEWORKS.md figures were for CPython 3.12; for this image (3.11) the pyarrow wheel is 55,016,622 bytes, not 55,043,763.
- C: has 42 GB free (96% used); the Docker disk file is 148.8 GB. The new layer adds about 65 MB compressed.
- No containers left running (all `--rm`).

DONE
