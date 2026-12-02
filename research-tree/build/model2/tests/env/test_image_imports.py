"""Every library imports at its pinned version (spec M14; the image list of 2 Dec plus the 18 wheels)."""
import importlib
import importlib.metadata as md
import sys

import pytest

PINS = {  # distribution name: version, as IMAGE-LIST.md and the lock
    "torch": "2.15.0+cu132", "transformers": "5.24.0", "sentence-transformers": "6.3.0", "accelerate": "1.16.0",
    "lightgbm": "4.7.0", "scikit-learn": "1.9.1", "tree-sitter": "0.27.0", "numpy": "2.4.6", "scipy": "1.17.1",
    "huggingface_hub": "2.4.0", "safetensors": "0.8.0", "tokenizers": "0.23.3", "pandas": "3.1.1",
    "pytest": "9.2.0", "hypothesis": "6.170.27", "pyarrow": "26.0.1", "tree-sitter-language-pack": "1.28.0",
    "torch-geometric": "2.8.1", "aiohttp": "3.14.5", "pyparsing": "3.3.3", "xxhash": "4.1.0",
    "sortedcontainers": "2.4.0", "iniconfig": "2.3.1", "pluggy": "1.7.0", "aiohappyeyeballs": "2.7.1",
    "attrs": "26.1.0", "frozenlist": "1.8.0", "aiosignal": "1.4.0", "multidict": "7.2.1", "propcache": "0.5.4",
    "yarl": "1.25.1",
}
MODULES = {"sentence-transformers": "sentence_transformers", "scikit-learn": "sklearn", "tree-sitter": "tree_sitter",
           "huggingface_hub": "huggingface_hub", "tree-sitter-language-pack": "tree_sitter_language_pack",
           "torch-geometric": "torch_geometric"}


def test_python():
    assert sys.version.startswith("3.11.2")


@pytest.mark.parametrize("dist,ver", sorted(PINS.items()))
def test_pinned_version_and_import(dist, ver):
    assert md.version(dist) == ver
    importlib.import_module(MODULES.get(dist, dist.replace("-", "_")))


def test_mapie_absent():
    with pytest.raises(md.PackageNotFoundError):
        md.version("mapie")


def test_cuda_build():
    import torch
    assert torch.version.cuda == "13.2"
