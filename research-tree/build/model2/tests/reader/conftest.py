"""The stand-in (mb-FIX) passed once through mb-ROWS's rows writer with this unit's facts lines, from the two list
sources of the one reader recipe (M4), then pre-tokenized for both readers' templates.

- The pipeline's list: every span of the question's store, as tests/rows stands in mb-MERGE's frozen list; the facts
  line in the anchor form, anchors drawn from the truth (the list's right spans) with one wrong anchor in ten.
- The graph family's list: the first 16 files of the stand-in's linear order (tests/rows' stand-in of mb-GCOL's), each
  file's two best spans read (mb-ROWS's `best_spans`); the start form, relative to the question's start files.
What later or other units own is stood in, for the tests only: L's hits from the store's word index, S's from the
hashed encoder of tests/rows, E's as the start sets' named files (kind path, no frames), P's votes none; the toy
tokenizers and models of toys.py. Everything else is the build's own code.
"""
import dataclasses
import types

import numpy as np
import pytest

from filefind.contract.standin import build
from filefind.labels import Git, carry_all, training_questions, training_weights
from filefind.reader.facts import draw_anchors, facts_line_for, span_facts
from filefind.reader.shards import ReaderShards, write_reader_shards
from filefind.replay import GIT_DEFAULT_RENAMES
from filefind.rows.codes import fit_edges
from filefind.rows.content import P_ANCHORS, P_FACTS_DROPPED
from filefind.rows.draw import best_spans
from filefind.rows.order import example_orders
from filefind.rows.prepare import prepare_repository, question_rows
from filefind.rows.store import write_rows
from filefind.stores import words as W
from filefind.stores.build import open_store
from tests.rows.conftest import CFG, SEED, Words, inputs_of

from .toys import tiny_reader, toy_tokenizer

LENGTH = 2048            # the shards' fixed length here (the pod's is the caller's: mb-TRAIN point 1)
GRAPH_FILES = 16


def channel_facts(prep, inp, con):
    q = prep.question
    n = con.execute("SELECT count(*) FROM spans").fetchone()[0]
    bm = W.search(con, q.text, max(n, 1)) if q.text.strip() else []
    l_hits = [types.SimpleNamespace(span_id=s, score=v) for s, v in bm][:200]
    sv = sorted(zip(inp.span_vectors.ids, inp.span_vectors.scores(inp.question_vector)), key=lambda t: (-t[1], t[0]))
    s_hits = [types.SimpleNamespace(span_id=s, score=float(v)) for s, v in sv][:200]
    e_hits = [types.SimpleNamespace(file=f, kind="path", depth=None) for f in sorted(inp.starts_by_kind["named"])]
    return span_facts(prep.span_file, e_hits, l_hits, s_hits, {}), dict(bm), dict(sv)


def graph_list(prep, inp, bm25, cosine):
    files = list(inp.file_order)[:GRAPH_FILES]
    by_file = {f: [] for f in files}
    for s, f in prep.span_file.items():
        if f in by_file:
            by_file[f].append((s, prep.span_kind[s]))
    best = best_spans(by_file, bm25, cosine)
    return tuple(files), tuple(s for f in files for s in best[f][:2])


def reader_pass(s, work, source: str, seed=SEED):
    """mb-ROWS's pass over the stand-in with this unit's facts lines, for one list source ('pipeline' | 'graph')."""
    t = s.fixture.tables
    repo = t["repos"][0]
    qs, ans = list(t["questions"]), list(t["answers"])
    gap = s.fixture.meta.gap_days if repo.group == "train" else None
    preps = prepare_repository(s.git_dir, repo, qs, ans, gap_days=gap, parse_cfg=CFG,
                               renames=GIT_DEFAULT_RENAMES, work_dir=work / "stores")
    _, counts = carry_all(Git(s.git_dir), qs, ans)
    tw = training_weights(training_questions(qs, counts), counts, [repo], repo.group)
    tok = Words()
    rng, rng_anchor = np.random.default_rng(seed), np.random.default_rng(seed + 1)
    rows, lines, anchors = [], {}, {}
    for p in preps:
        inp = inputs_of(p, tw, tok)
        con = open_store(p.store)
        try:
            facts, bm25, cosine = channel_facts(p, inp, con)
            if source == "pipeline":
                lst = tuple(sorted(p.span_file))
                right = set(p.right_spans)
                truth = [x for x in lst if x in right]
                pool = [x for x in lst if x not in right and p.span_file[x] not in p.guard.files]
                anchors[p.question.question_id] = draw_anchors(truth, pool, p.span_file, rng_anchor)
                line = facts_line_for(con, facts, "anchor", anchors[p.question.question_id], p.question.asked_at)
                inp = dataclasses.replace(inp, reader_list=lst, reader_files=None, facts_line=line)
            else:
                files, read = graph_list(p, inp, bm25, cosine)
                starts = sorted(set().union(*(set(v) for v in inp.starts_by_kind.values())))
                line = facts_line_for(con, facts, "start", starts, p.question.asked_at)
                inp = dataclasses.replace(inp, reader_list=read, reader_files=files, facts_line=line)
        finally:
            con.close()
        lines[p.question.question_id] = line
        rows.append(question_rows(p, inp, rng))
    edges = fit_edges(np.concatenate([r.linear.rows.X for r in rows if r.linear is not None]))
    out = write_rows(work / "rows", rows, span_text={p.question.question_id: p.span_text for p in preps},
                     encode_question=tok.encode, encode_tokens=tok.encode, pad_id=0, len_question=2048, len_span=1024, edges=edges,
                     p_anchors=P_ANCHORS, p_facts_dropped=P_FACTS_DROPPED)
    kinds = {q.question_id: q.kind for q in qs}
    orders = example_orders(tw, kinds, seed)
    loss_weight = {q: tw.weight[q] / tw.kind_total[kinds[q]] for q in tw.weight}
    return types.SimpleNamespace(standin=s, preps={p.question.question_id: p for p in preps},
                                 rows={r.question_id: r for r in rows}, lines=lines, anchors=anchors, out=out,
                                 orders=orders, loss_weight=loss_weight, tw=tw)


def corpus_texts(*passes):
    texts = []
    for ps in passes:
        for r in ps.rows.values():
            texts.append(r.text)
            for c in r.contents:
                texts += [c.path, c.facts, c.code]
    return texts


@pytest.fixture(scope="session")
def standin(tmp_path_factory):
    return build(tmp_path_factory.mktemp("standin") / "corpus")


@pytest.fixture(scope="session")
def pipeline(standin, tmp_path_factory):
    return reader_pass(standin, tmp_path_factory.mktemp("pipeline"), "pipeline")


@pytest.fixture(scope="session")
def graph(standin, tmp_path_factory):
    return reader_pass(standin, tmp_path_factory.mktemp("graph"), "graph")


@pytest.fixture(scope="session")
def toks(pipeline, graph):
    texts = corpus_texts(pipeline, graph)
    return {t: toy_tokenizer(t, texts) for t in ("150m", "0.6b")}


@pytest.fixture(scope="session")
def shards(pipeline, graph, toks, tmp_path_factory):
    """{(source, template): ReaderShards}: each list source's rows pre-tokenized for each reader."""
    out = {}
    for name, ps in (("pipeline", pipeline), ("graph", graph)):
        for t, tok in toks.items():
            d = tmp_path_factory.mktemp(f"shards-{name}-{t}")
            write_reader_shards(ps.out, d / "s", t, tok, LENGTH, tok.pad_token_id)
            out[(name, t)] = ReaderShards(d / "s")
    return out


@pytest.fixture
def reader(toks, tmp_path):
    def make(template, seed=0):
        return tiny_reader(template, toks[template], tmp_path / f"model-{template}-{seed}", seed)
    return make
