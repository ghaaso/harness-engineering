"""Both readers' inputs decode to the same content (the row's check; spec M5 point 2: one content per item for both
readers, cut once; the 0.6 B takes the same text inside its own template, whose caps of 384 and 512 are replaced).

The break it catches: a reader's input that cuts again (count5 timed the 0.6 B with its code cut to 424 tokens so that
its template fit 700; a tokenizer's max_length truncation), drops or reorders a part, puts the kind elsewhere for one
reader, or pairs an item with another item's text.

The expected frames are written here from their sources, not taken from the code: the 150 M pair as count5 built it
([CLS] query [SEP] document [SEP]); the 0.6 B as Qwen3-Reranker-0.6B's card gives its prefix and suffix
(docs/program/hypotheses/one-model/facts/reader-cards.md) around count5's instruction. Both decoded with each
reader's own tokenizer (two different byte-level BPE stand-ins) and parsed back to (kind, question, path, facts, code).
"""
import pyarrow.parquet as pq

PREFIX = ("<|im_start|>system\nJudge whether the Document meets the requirements based on the Query and the "
          "Instruct provided. Note that the answer can only be \"yes\" or \"no\".<|im_end|>\n<|im_start|>user\n"
          "<Instruct>: Given a question about a code repository, retrieve the source file that answers it\n<Query>: ")
MIDDLE = "\n<Document>: "
SUFFIX = "<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n"


def parse_query_document(query, document):
    assert query.startswith("[") and "] " in query
    kind, question = query[1:query.index("] ")], query[query.index("] ") + 2:]
    path, facts, code = document.split("\n", 2)
    return kind, question, path, facts, code


def decoded(tok, row_ids, n):
    return tok.decode([int(x) for x in row_ids[:n]], skip_special_tokens=False)


def parse_150m(text):
    assert text.startswith("[CLS]") and text.endswith("[SEP]")
    parts = text[len("[CLS]"):-len("[SEP]")].split("[SEP]")
    assert len(parts) == 2
    return parse_query_document(*parts)


def parse_06b(text):
    assert text.startswith(PREFIX) and text.endswith(SUFFIX)
    parts = text[len(PREFIX):-len(SUFFIX)].split(MIDDLE)
    assert len(parts) == 2
    return parse_query_document(*parts)


def test_both_readers_decode_every_item_to_its_stored_content(pipeline, graph, shards, toks):
    for name, ps in (("pipeline", pipeline), ("graph", graph)):
        stored = pq.read_table(ps.out / "reader.parquet").to_pylist()
        a, b = shards[(name, "150m")], shards[(name, "0.6b")]
        assert a.span_ids == b.span_ids == tuple(r["span_id"] for r in stored)
        ra = a.set.rows(range(len(stored)))
        rb = b.set.rows(range(len(stored)))
        longer = dropped = 0
        for j, r in enumerate(stored):
            want = (r["kind"], r["question"], r["path"], r["facts"], r["code"])
            got_a = parse_150m(decoded(toks["150m"], ra["ids"][j], ra["n_tok"][j]))
            got_b = parse_06b(decoded(toks["0.6b"], rb["ids"][j], rb["n_tok"][j]))
            assert got_a == want, (name, j)
            assert got_b == want, (name, j)
            longer += int(rb["n_tok"][j]) > int(ra["n_tok"][j])
            dropped += r["facts"] == ""
        assert longer == len(stored)          # the 0.6 B's template adds its frame and cuts nothing
        assert 0 < dropped < len(stored)      # items with the facts line dropped decode to it dropped, in both
