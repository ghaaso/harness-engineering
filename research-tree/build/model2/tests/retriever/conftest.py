"""The stand-in (mb-FIX) passed once through mb-ROWS's rows writer, exactly as mb-ROWS's own tests pass it
(`tests.rows.conftest.run_pass`: its word tokenizer, pad id 0, and the stand-ins it names for later units), so the
retriever is fed the rows the build writes. Also a tiny encoder, built here from a configuration (nothing is
downloaded): a 2-layer BERT of width 32 over the pass's vocabulary, mean pooling, as a sentence-transformers model."""
import os

import pytest

os.environ.setdefault("HF_HUB_OFFLINE", "1")
os.environ.setdefault("TRANSFORMERS_OFFLINE", "1")

from filefind.contract.standin import build  # noqa: E402
from filefind.retriever.data import RetrieverData, RowsSet  # noqa: E402
from tests.rows.conftest import run_pass  # noqa: E402

PAD = 0   # run_pass writes the shards with pad id 0 (its word tokenizer's)


def by_repository_and_span(repository, base_commit, span_id):
    """The test's count key: one span per repository and span id (the key itself is handed back)."""
    return (repository, span_id)


def rows_set(passed, repository):
    return RowsSet(repository, passed.out, {q: p.span_file for q, p in passed.preps.items()})


@pytest.fixture(scope="session")
def passed(tmp_path_factory):
    s = build(tmp_path_factory.mktemp("standin") / "corpus")
    return run_pass(s, tmp_path_factory.mktemp("pass"))


@pytest.fixture(scope="session")
def data(passed):
    return RetrieverData([rows_set(passed, "gh-0")], count_key=by_repository_and_span)


def tiny_model(directory, vocab_words, seed):
    """A random 2-layer BERT (width 32) with a word-level tokenizer over `vocab_words`, saved and loaded back as a
    sentence-transformers model (Transformer + mean pooling)."""
    import torch
    from sentence_transformers import SentenceTransformer
    from sentence_transformers.sentence_transformer.modules import Pooling, Transformer
    from transformers import BertConfig, BertModel, BertTokenizerFast

    torch.manual_seed(seed)
    # [PAD] at 0 and the pass's words at their own ids, so a word the BERT tokenizer keeps whole keeps its shard id
    vocab = ["[PAD]"] + [w if w and not w.startswith("[") else f"[w{k}]" for k, w in enumerate(vocab_words, 1)]
    vocab += ["[UNK]", "[CLS]", "[SEP]", "[MASK]"]
    os.makedirs(directory, exist_ok=True)
    with open(os.path.join(directory, "vocab.txt"), "w", encoding="utf-8") as f:
        f.write("\n".join(dict.fromkeys(vocab)) + "\n")
    tok = BertTokenizerFast(vocab_file=os.path.join(directory, "vocab.txt"), do_lower_case=False)
    cfg = BertConfig(vocab_size=max(len(vocab), len(vocab_words)) + 8, hidden_size=32, num_hidden_layers=2,
                     num_attention_heads=2, intermediate_size=64, max_position_embeddings=2048)
    BertModel(cfg).save_pretrained(directory)
    tok.save_pretrained(directory)
    tr = Transformer(directory, max_seq_length=512)
    return SentenceTransformer(modules=[tr, Pooling(32, "mean")], device="cpu")
