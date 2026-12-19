"""The whole path on the fixture, on processors (row mb-SMOKE; plan row C56 and the end check; spec M15 points 2, 4, 6).

Stand-in repository (mb-FIX) -> replay, stores and labels -> the rows writer -> the retriever's examples -> a trained
encoder (a random 2-layer BERT of width 32: the pretrained weights are the card run's) -> the same job killed at the end
of step 12 and resumed from its checkpoint of step 10 -> re-encoded spans -> a file order per question -> the measure
-> the SMOKE line -> the end check. The same functions drive the card run; only the encoder, the tokenizer and the
device differ there.

Worked by hand (the fixture's own numbers: tests/fixture/NOTES.md and the rows tests): the stand-in has 16 retriever
examples (one per right span drawn), so 12 passes are 192 example slots; at the recipe's global batch of 8 that is 24
optimiser steps. A checkpoint every 10 steps gives checkpoints at 10 and 20; a run cut at the end of step 12 (before step
12's save) leaves checkpoint-10, and the resumed run redoes steps 11 to 24. So the resumed run's last 14 steps are the
unbroken run's last 14 steps, and its weights must equal the unbroken run's. The fixed steps reached by a 24-step run
are 1 and 10 (the next fixed step is 50): the SMOKE line holds two losses.

The breaks these catch: a resume that does not restore the data position or the random state (weights differ from the
unbroken run), an optimizer whose state is not restored, a loss that does not fall, rows that leak the planted future
token, a retriever example whose positive is not a span of a right file, a SMOKE line missing a field.
"""
import dataclasses
import math

import numpy as np
import pytest

from filefind.contract.standin import build
from filefind.retriever.data import RetrieverData, RowsSet
from filefind.retriever.recipe import RECIPE
from filefind.retriever.reencode import reencode_store
from filefind.stores.vectors import VectorStore
from smoke import jobs, line, path
from tests.retriever.conftest import PAD, by_repository_and_span, tiny_model
from tests.rows.conftest import Words

PASSES = 12
CUT_AT, CKPT_EVERY = 12, 10


@pytest.fixture(scope="module")
def ran(tmp_path_factory):
    work = tmp_path_factory.mktemp("whole")
    s = build(tmp_path_factory.mktemp("standin") / "corpus")
    tok = Words()
    passed = path.rows_pass(s, work, tok, encode_question=tok.encode, encode_tokens=tok.encode, pad_id=PAD,
                            len_question=2048, len_span=1024)
    data = RetrieverData([RowsSet("gh-0", passed.out, {q: p.span_file for q, p in passed.preps.items()})],
                         count_key=by_repository_and_span)
    n = len(data)
    rng = np.random.default_rng(5)
    order = [int(i) for _ in range(PASSES) for i in rng.permutation(n)]
    recipe = dataclasses.replace(RECIPE, lr=1e-3, precision="fp32")
    words = passed.tok.words[1:]
    counter = iter(range(100))

    def make():
        return tiny_model(work / f"enc{next(counter)}", words, seed=0)

    common = dict(pad_id=PAD, mini_batch_size=4, checkpoint_steps=CKPT_EVERY, use_cpu=True, seed=0)
    a, losses_a = jobs.run_retriever(make, data, order, recipe, work / "unbroken", **common)
    with pytest.raises(jobs.Died):
        jobs.run_retriever(make, data, order, recipe, work / "cut", die_at=CUT_AT, **common)
    cut_ckpt = jobs.last_checkpoint(work / "cut")
    b, losses_b = jobs.run_retriever(make, data, order, recipe, work / "cut", resume=True, **common)
    return dict(work=work, standin=s, passed=passed, data=data, order=order, a=a, b=b, losses_a=losses_a,
                losses_b=losses_b, cut_ckpt=cut_ckpt, make=make, tok=tok)


def test_the_stand_in_gives_sixteen_examples_and_twenty_four_steps(ran):
    assert len(ran["data"]) == 16
    assert len(ran["order"]) == 192
    assert [s for s, _ in ran["losses_a"]] == list(range(1, 25))


def test_the_loss_falls(ran):
    v = [x for _, x in ran["losses_a"]]
    assert all(math.isfinite(x) for x in v)
    assert float(np.mean(v[:5])) > 2 * float(np.mean(v[-5:])), v


def test_a_kill_at_step_12_leaves_the_checkpoint_of_step_10_and_the_resume_equals_the_unbroken_run(ran):
    assert ran["cut_ckpt"].endswith("checkpoint-10")
    # the resumed process ran only the steps after the checkpoint (14 of 24), the unbroken one all 24
    assert ran["b"].step_log.steps == list(range(11, 25))
    assert ran["a"].step_log.steps == list(range(1, 25))
    ok, rel = jobs.weights_close(ran["b"].model, ran["a"].model, rtol=1e-4)
    print("largest relative difference of the weights, resumed against unbroken:", rel)
    assert ok, rel
    la, lb = dict(ran["losses_a"]), dict(ran["losses_b"])
    assert sorted(lb) == sorted(la) == list(range(1, 25))
    for step in range(11, 25):                 # the steps the resumed run redid
        assert lb[step] == pytest.approx(la[step], rel=1e-4), step


def test_the_whole_path_scores_the_fixture_and_prints_a_smoke_line(ran):
    passed, work, make = ran["passed"], ran["work"], ran["make"]
    model = ran["a"].model
    qvec, spans = {}, {}
    for qid, prep in passed.preps.items():
        vs = reencode_store(prep.store, model, out_dir=work / "vec" / qid.replace("/", "_"), name="tuned", batch_size=16)
        spans[qid] = (vs.ids, vs.matrix.astype(np.float32))
        qvec[qid] = np.asarray(model.encode([prep.question.text], normalize_embeddings=True, convert_to_numpy=True,
                                            show_progress_bar=False)[0], dtype=np.float32)
        assert abs(np.linalg.norm(qvec[qid]) - 1.0) < 2e-3
    scorer = path.score_fixture(passed, qvec, spans)
    assert 0.0 <= scorer["measure_mean"] <= 1.0 and scorer["questions"] >= 6
    ok, _ = jobs.weights_close(ran["b"].model, ran["a"].model, rtol=1e-4)
    la = dict(ran["losses_a"])
    rec = {"versions": line.versions(), "card": line.card_name(), "job": "retriever", "steps": 24,
           "loss_at": {s: la[s] for s in line.LOSS_STEPS if s <= 24}, "examples_seen": 24 * 8,
           "checkpoint_hash": line.checkpoint_hash(work / "unbroken"), "resumed_equals_unbroken": ok, "scorer": scorer}
    text = line.format_line(rec)
    print(text[:400])
    assert line.parse_line(text)["steps"] == 24
    assert sorted(line.parse_line(text)["loss_at"]) == [1, 10]
    assert rec["resumed_equals_unbroken"] is True


def test_the_end_check(ran):
    for ln in path.end_check(ran["passed"]):
        print(ln)


def test_the_end_check_fails_when_the_planted_token_is_in_a_span(ran):
    passed = ran["passed"]
    qid = sorted(passed.preps)[0]
    prep = passed.preps[qid]
    sid = sorted(prep.span_text)[0]
    old = prep.span_text[sid]
    prep.span_text[sid] = old + " " + path.PLANTED_TOKEN
    try:
        with pytest.raises(AssertionError, match="planted"):
            path.end_check(passed)
    finally:
        prep.span_text[sid] = old
