"""One pass in time per repository (MH 729-731; plan row C64): each question replayed at its base commit, cut at its
moment, stored, labelled and guarded; then its rows drawn.

    preps = prepare_repository(git_dir, repo, questions, answers, gap_days=..., parse_cfg=..., renames=..., work_dir=...)
    rows = question_rows(prep, RowInputs(...), rng)        # store.QuestionRows, written by store.write_rows

What a later unit or the caller owns is a required input of `RowInputs` (nothing is chosen here): the frozen
encoder's vectors (C05, C08), the start sets and channel H's start weights (mb-CHAN point 1), the reader's frozen list
(mb-MERGE), the linear stage's question table and its order of files (mb-GCOL), the facts line (mb-READ), the 150 M
tokenizer's offsets.
"""
from __future__ import annotations

import dataclasses
import re
import sqlite3
from pathlib import Path

from filefind.channels.h import channel_h
from filefind.labels.carry import RIGHT, Git, carry_question
from filefind.labels.units import right_spans as label_right_spans
from filefind.replay.driver import QuestionInput, replay
from filefind.stores import words as W
from filefind.stores.build import build_store, open_store

from .content import cut_content, item_draws
from .draw import (POOL_BM25, POOL_ENCODER, POOL_PARTNERS, best_spans, graph_reader_items, linear_rows, reader_items,
                   retriever_examples, retriever_pool)
from .guard import RowsError, guard, later_history
from .store import QuestionRows
from .timecut import commit_tokens, cut_replay


@dataclasses.dataclass(frozen=True)
class _Span:
    id: str
    file: str
    kind: str
    start_line: int
    end_line: int


@dataclasses.dataclass(frozen=True)
class Prepared:
    question: QuestionInput
    group: str
    cut: tuple                # shas the time cut removed
    store: Path               # the question's store, built from the cut replay
    labels: tuple             # its FileLabels
    counts: object            # its QuestionCounts
    right_spans: tuple        # right span ids of its rankable right files
    span_file: dict
    span_text: dict
    span_kind: dict
    guard: object


def _safe(qid: str) -> str:
    return re.sub(r"[^A-Za-z0-9._-]", "_", qid)


def prepare_repository(git_dir, repo, questions, answers, *, gap_days, parse_cfg, renames, work_dir) -> tuple:
    """`repo`: the contract's repository row (its group, its head commit); `questions`, `answers`: its rows.
    Questions are taken in time order. The head is replayed once, for the training group's later history only."""
    work = Path(work_dir)
    work.mkdir(parents=True, exist_ok=True)
    head = None
    if repo.group == "train":
        head = replay(git_dir, QuestionInput(question_id=f"{repo.repo_id}/head", kind="change", text="",
                                             asked_at=None, base_commit=repo.head_commit, patch=""), renames)
    by_q: dict = {}
    for a in answers:
        by_q.setdefault(a.question_id, []).append(a)
    git = Git(git_dir)
    out = []
    for q in sorted(questions, key=lambda r: (str(r.asked_at), r.question_id)):
        qi = QuestionInput.from_row(q)
        full = replay(git_dir, qi, renames)
        kept, cut = cut_replay(full)
        path = work / f"{_safe(qi.question_id)}.sqlite"
        build_store(path, kept, parse_cfg)
        labels, counts = carry_question(git, q, by_q.get(q.question_id, []))
        if repo.group == "train":
            g = guard(qi, labels, "train", later=later_history(head, full), gap_days=gap_days)
        else:
            g = guard(qi, labels, repo.group)
        con = open_store(path)
        try:
            rows = con.execute("SELECT id, file, kind, start_line, end_line, content FROM spans").fetchall()
        finally:
            con.close()
        spans_of: dict = {}
        for i, f, k, a, b, _ in rows:
            spans_of.setdefault(f, []).append(_Span(i, f, k, a, b))
        right = []
        for lb in labels:
            if lb.status == RIGHT:
                right.extend(label_right_spans(lb, spans_of.get(lb.base_path, [])).right)
        out.append(Prepared(qi, repo.group, cut, path, labels, counts, tuple(dict.fromkeys(right)),
                            {r[0]: r[1] for r in rows}, {r[0]: r[5] for r in rows}, {r[0]: r[2] for r in rows}, g))
    return tuple(out)


@dataclasses.dataclass(frozen=True)
class RowInputs:
    question_vector: object       # the frozen encoder's vector of the question (C08)
    span_vectors: object          # stores.vectors.VectorStore of every span of the question's store
    h_starts: dict                # channel H's start files and weights (mb-CHAN point 1)
    reader_list: tuple            # the span ids the reader reads, in the list's order (mb-MERGE; M4 for the graph family)
    reader_files: object          # None for the pipeline's list (M5 point 3: its right spans are the positives); for the
                                  # graph family the 16 files of its frozen list (M4: all their right spans, read or not)
    facts_line: object           # callable(span id) -> the facts line text (mb-READ)
    offsets: object               # the 150 M tokenizer's token spans of a text (M5 point 2)
    table: object                 # mb-GCOL's QuestionTable, or None for a question with no first-stage rows
    weight: float                 # the question's weight over its kind's total (mb-LABEL; stage.question_weight)
    file_order: tuple             # the linear stage's files, best first (the hybrid's file tokens: the top 200)
    starts_by_kind: dict          # {"change"|"named"|"trace": {file: weight}} (M1's start sets)


def question_rows(prep: Prepared, inp: RowInputs, rng) -> QuestionRows:
    q = prep.question
    banned = prep.guard.files
    con = open_store(prep.store)
    try:
        n_spans = con.execute("SELECT count(*) FROM spans").fetchone()[0]
        bm = W.search(con, q.text, max(n_spans, 1)) if q.text.strip() else []
        bm25 = {s: v for s, v in bm}
        cos = {s: float(v) for s, v in zip(inp.span_vectors.ids, inp.span_vectors.scores(inp.question_vector))}
        enc = [s for s, _ in sorted(cos.items(), key=lambda kv: (-kv[1], kv[0]))]
        partners = channel_h(con, inp.h_starts, q.asked_at) if inp.h_starts else {}
        top_partners = [f for f, _ in sorted(partners.items(), key=lambda kv: (-kv[1], kv[0]))][:POOL_PARTNERS]
        by_file: dict = {}
        for s, f in prep.span_file.items():
            if f in top_partners:
                by_file.setdefault(f, []).append((s, prep.span_kind[s]))
        order = best_spans(by_file, bm25, cos)
        partner_best = [order[f][0] for f in top_partners if order.get(f)]
        pool = retriever_pool([s for s, _ in bm][:POOL_BM25], enc[:POOL_ENCODER], partner_best, prep.span_file,
                              banned)
        pair = prep.counts.has_pair        # M8 point 1: a question with no rankable right file gives no training pair
        retr = retriever_examples(q.question_id, prep.right_spans, pool, rng) if pair else ()
        if not pair:
            items = ()
        elif inp.reader_files is None:
            items = reader_items(q.question_id, inp.reader_list, prep.span_file, prep.right_spans, banned, rng)
        else:
            items = graph_reader_items(q.question_id, inp.reader_files, inp.reader_list, prep.span_file,
                                       prep.right_spans, banned, rng)
        contents = tuple(cut_content(q.kind, q.text, it.file, inp.facts_line(it.span_id), prep.span_text[it.span_id],
                                     inp.offsets) for it in items)
        anchors, dropped = item_draws(len(items), rng)
        lin = linear_rows(inp.table, banned, rng, inp.weight) if (pair and inp.table is not None) else None
        files = tuple(inp.file_order)[:200]
        sk = inp.starts_by_kind
        unknown = set(sk) - {"change", "named", "trace"}
        if unknown:
            raise RowsError(f"{q.question_id}: start kinds {sorted(unknown)} are not M1's")
        ftok = tuple((f, sk.get("change", {}).get(f, 0.0), sk.get("named", {}).get(f, 0.0),
                      sk.get("trace", {}).get(f, 0.0)) for f in files)
        starts = set().union(*(set(v) for v in sk.values())) if sk else set()
        ctok = commit_tokens(con, starts, files, q.asked_at)
    except sqlite3.Error as e:
        raise RowsError(f"{q.question_id}: the store could not be read: {e}") from None
    finally:
        con.close()
    return QuestionRows(q.question_id, q.kind, prep.group, q.asked_at, q.base_commit, q.text, prep.cut,
                        tuple(sorted(banned)), retr, items, contents, anchors, dropped, lin, ftok, ctok)
