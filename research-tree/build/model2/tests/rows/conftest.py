"""The stand-in (mb-FIX) passed once through the rows writer, for every test of this folder.

What a later unit owns is stood in here, for the tests only (none of it is a choice of the build): a word tokenizer
(the 150 M reader's and the retriever's tokenizers), a hashed bag-of-words encoder (the frozen base encoder), all spans
of the question's store as the reader's list (mb-MERGE's frozen list), a three-column question table (mb-GCOL's), the
patch's files and the files the text names by path as start sets, a fixed facts line (mb-READ's). The parser's window
size and token counter are the fixture values mb-STORES' tests use.
"""
import re
import types
import zlib

import numpy as np
import pytest

from filefind.contract.standin import build
from filefind.graph.first_stage.stage import QuestionTable
from filefind.labels import Git, carry_all, training_questions, training_weights
from filefind.parse.spans import ParseConfig
from filefind.replay import GIT_DEFAULT_RENAMES
from filefind.rows.codes import fit_edges
from filefind.rows.content import P_ANCHORS, P_FACTS_DROPPED
from filefind.rows.guard import patch_paths
from filefind.rows.prepare import RowInputs, prepare_repository, question_rows
from filefind.rows.store import read_rows, write_rows
from filefind.stores.build import open_store
from filefind.stores.vectors import VectorStore

TOKEN = "STANDIN_FUTURE_TOKEN_7f3a9c51e2d84b06"
SEED = 20261202
DIM = 16


class Words:
    """A word tokenizer: tokens are runs of non-space characters; ids from a vocabulary grown as words are met."""

    def __init__(self):
        self.vocab, self.words = {}, [None]   # id 0 is the pad

    def offsets(self, text):
        return [m.span() for m in re.finditer(r"\S+", text)]

    def encode(self, text):
        out = []
        for w in re.findall(r"\S+", text):
            if w not in self.vocab:
                self.vocab[w] = len(self.words)
                self.words.append(w)
            out.append(self.vocab[w])
        return out

    def decode(self, ids):
        return " ".join(self.words[i] for i in ids if i != 0)


def embed(text: str) -> np.ndarray:
    v = np.zeros(DIM, dtype=np.float32)
    for w in re.findall(r"[A-Za-z_]+", text.lower()):
        v[zlib.crc32(w.encode()) % DIM] += 1.0
    return v


def words_count(text: str) -> int:
    return len(text.split())


CFG = ParseConfig(window_lines=20, window_overlap=5, token_counter=words_count)


def tree_files(prep):
    con = open_store(prep.store)
    try:
        return [p for (p,) in con.execute("SELECT path FROM files ORDER BY path")]
    finally:
        con.close()


def starts_of(prep, files):
    q = prep.question
    change = {f: 1.0 for f in sorted(patch_paths(q.patch)) if f in files}
    named = {f: 1.0 for f in files if f in q.text}
    return {"change": change, "named": named}


def table_of(prep, files, right_files):
    n_spans = {f: 0 for f in files}
    for s, f in prep.span_file.items():
        n_spans[f] += 1
    X = np.array([[n_spans[f], len(f), float(f.endswith(".py"))] for f in files], dtype=np.float64)
    folders = {f.rsplit("/", 1)[0] for f in starts_of(prep, files)["change"]} | {
        f.rsplit("/", 1)[0] for f in starts_of(prep, files)["named"]}
    whole = np.array([("/" in f and f.rsplit("/", 1)[0] in folders) for f in files])
    return QuestionTable(prep.question.question_id, prep.question.kind, tuple(files), X, np.zeros(len(files)),
                         whole, frozenset(right_files))


def inputs_of(prep, tw, tok):
    files = tree_files(prep)
    ids = sorted(prep.span_file)
    vs = VectorStore.from_vectors(ids, [embed(prep.span_text[s]) for s in ids])
    right_files = {lb.base_path for lb in prep.labels if lb.status == "right"}
    sk = starts_of(prep, files)
    h = {**sk["change"], **sk["named"]}
    order = sorted(files, key=lambda f: (-sum(1 for x in prep.span_file.values() if x == f), f))
    kind = prep.question.kind
    return RowInputs(question_vector=embed(prep.question.text), span_vectors=vs, h_starts=h,
                     reader_list=tuple(ids), reader_files=None, facts_line=lambda s: "facts: joint 2 named 0",
                     offsets=tok.offsets, table=table_of(prep, files, right_files),
                     weight=tw.weight[prep.question.question_id] / tw.kind_total[kind], file_order=tuple(order),
                     starts_by_kind=sk)


def run_pass(s, work, questions=None, group=None, seed=SEED, edges=None):
    """Prepare, draw and write the rows of the stand-in's questions (all, or those given), as the pass would."""
    t = s.fixture.tables
    repo = t["repos"][0]
    if group is not None:
        import dataclasses
        repo = dataclasses.replace(repo, group=group)
    qs = list(questions if questions is not None else t["questions"])
    ids = {q.question_id for q in qs}
    ans = [a for a in t["answers"] if a.question_id in ids]
    preps = prepare_repository(s.git_dir, repo, qs, ans, gap_days=(s.fixture.meta.gap_days if repo.group == "train"
                                                                    else None),
                               parse_cfg=CFG, renames=GIT_DEFAULT_RENAMES, work_dir=work / "stores")
    _, counts = carry_all(Git(s.git_dir), qs, ans)
    tw = training_weights(training_questions(qs, counts), counts, [repo], repo.group)
    tok = Words()
    rng = np.random.default_rng(seed)
    inputs = {p.question.question_id: inputs_of(p, tw, tok) for p in preps}
    rows = [question_rows(p, inputs[p.question.question_id], rng) for p in preps]
    if edges is None:   # fitted on the training group only; a pass of another group is handed the training edges
        edges = fit_edges(np.concatenate([r.linear.rows.X for r in rows if r.linear is not None and r.group == "train"]))
    # the question unprompted here, as before the review of mb-RETR (B2), so every pass of these tests and of
    # tests/retriever keeps its rows; a prompted question is test_shard_roundtrip's case
    out = write_rows(work / "rows", rows, span_text={p.question.question_id: p.span_text for p in preps},
                     encode_question=tok.encode, encode_tokens=tok.encode, pad_id=0, len_question=2048,
                     len_span=1024, edges=edges, p_anchors=P_ANCHORS, p_facts_dropped=P_FACTS_DROPPED)
    return types.SimpleNamespace(standin=s, repo=repo, preps={p.question.question_id: p for p in preps},
                                 rows={r.question_id: r for r in rows}, inputs=inputs, tw=tw, counts=counts,
                                 tok=tok, edges=edges, out=out, read=read_rows(out))


@pytest.fixture(scope="session")
def standin(tmp_path_factory):
    return build(tmp_path_factory.mktemp("standin") / "corpus")


@pytest.fixture(scope="session")
def passed(standin, tmp_path_factory):
    return run_pass(standin, tmp_path_factory.mktemp("pass"))


def qid(short: str) -> str:
    return "gh-0/" + short
