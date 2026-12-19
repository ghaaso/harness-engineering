"""No stored fact dated at or after its question's moment (plan row C60; CP 286-287: "the time cut is applied where rows
are written, so the leak tests run on stored rows"; MH 611-612: refuted if "a leak test finds a fact dated at or after
the asking time"; D 9.4).

The breaks these catch:
- a writer that reads past the question's base commit: the planted future commit's token anywhere in the stored rows
  (tables and the decoded shards), or a stored commit fact that git does not reach from the base commit;
- the time cut taken out: a question whose base history holds commits dated after its moment keeps them in its store
  and its stored rows (built here from I3/1 with its moment moved back, the clock-skew case);
- a leak test that cannot see a leak: a planted later commit must be reported.
Dates and reachability are read from the stand-in's own history (standin_history.COMMITS) and from git, never from the
writer.
"""
import dataclasses
import datetime as dt

from filefind.contract import standin_history as H
from filefind.rows.timecut import leak_check
from filefind.stores.build import open_store
from filefind.stores.changes import parse_time

from tests.fixture.gitread import is_ancestor

from .conftest import TOKEN, qid, run_pass

# committer time of every commit of the stand-in, by label, written in its history (field 5), UTC
COMMITTED = {c[0]: c[5] for c in H.COMMITS}


def _utc(s: str) -> dt.datetime:
    return dt.datetime.fromisoformat(s).replace(tzinfo=dt.timezone.utc)


def _commit_facts(p):
    qs = {q["question_id"]: q for q in p.read["questions"]}
    return [{"question_id": t["question_id"], "asked_at": qs[t["question_id"]]["asked_at"],
             "base_commit": qs[t["question_id"]]["base_commit"], "sha": t["sha"],
             "committer_time": t["committer_time"]} for t in p.read["tokens"] if t["token"] == "commit"]


def test_stored_commit_facts_are_reachable_and_before_the_moment(passed):
    s = passed.standin
    label_of = {v: k for k, v in s.sha.items()}
    facts = _commit_facts(passed)
    assert len({f["question_id"] for f in facts}) >= 6      # not vacuous: most questions have commit tokens
    for f in facts:
        assert is_ancestor(s, f["sha"], f["base_commit"])
        assert _utc(COMMITTED[label_of[f["sha"]]]) < parse_time(f["asked_at"])
    assert leak_check(facts, s.git_dir) == []
    # every question's store, from which its rows were drawn, holds no commit dated at or after its moment
    for q, prep in passed.preps.items():
        con = open_store(prep.store)
        try:
            times = [t for (t,) in con.execute("SELECT committer_time FROM commits")]
        finally:
            con.close()
        assert times and all(parse_time(t) < parse_time(prep.question.asked_at) for t in times)
    # under the contract's check 2 (the stand-in passes it) the cut removes nothing
    assert all(q["n_cut"] == 0 and q["cut"] == [] for q in passed.read["questions"])


def test_the_planted_future_token_is_in_no_stored_row(passed):
    s = passed.standin
    assert "future" in s.sha                                  # the planted commit exists in the repository
    texts = []
    for name in ("questions", "retriever", "reader", "linear", "tokens"):
        for row in passed.read[name]:
            for v in row.values():
                texts.extend(v if isinstance(v, list) else [v])
    flat = [x for x in texts if isinstance(x, str)]
    assert len(flat) > 100                                    # not vacuous
    assert not [x for x in flat if TOKEN in x or s.sha["future"] in x]
    sh = passed.read["retriever_shard"]
    for i in range(len(sh)):
        r = sh.rows([i])
        decoded = [passed.tok.decode(r["q_ids"][0]), passed.tok.decode(r["pos_ids"][0])]
        decoded += [passed.tok.decode(n) for n in r["neg_ids"][0][: int(r["neg_n"][0])]]
        assert not [d for d in decoded if TOKEN in d]


def test_the_leak_test_reports_a_planted_later_commit(passed):
    s = passed.standin
    q = next(x for x in passed.read["questions"] if x["question_id"] == qid("I1/1"))
    # `future` (2025-08-01T09:00) is after every moment and reachable from no base commit
    planted = {"question_id": q["question_id"], "asked_at": q["asked_at"], "base_commit": q["base_commit"],
               "sha": s.sha["future"], "committer_time": "2025-08-01T09:00:00.000000Z"}
    found = leak_check([planted], s.git_dir)
    assert {f[2].split(",")[0].split(" ")[0] for f in found} == {"not", "dated"}
    # a reachable commit stored with a date that is not git's is reported too
    shift = dict(planted, sha=s.sha["merge1"], committer_time="2025-03-15T10:00:01.000000Z")
    assert [f[2] for f in leak_check([shift], s.git_dir)] == [
        "stored date 2025-03-15T10:00:01.000000Z is not git's 2025-03-15T10:00:00.000000Z"]


def test_commits_dated_after_the_moment_are_cut_where_rows_are_written(standin, tmp_path):
    # I3/1's base is r2x; its moment moved from 2025-04-20T10:00 back to 2025-04-05T00:00. Of the 11 commits reachable
    # from r2x (tests/replay/test_no_leak.py), r1x and r2x were committed 2025-04-10T09:00 (rebased in PR #2, standin
    # history), after the new moment; squash4 (2025-04-02T09:00) and the eight before it stay.
    i3 = next(q for q in standin.fixture.tables["questions"] if q.question_id == qid("I3/1"))
    moved = dataclasses.replace(i3, asked_at=dt.datetime(2025, 4, 5, tzinfo=dt.timezone.utc))
    p = run_pass(standin, tmp_path, questions=[moved])
    want_cut = sorted([standin.sha["r1x"], standin.sha["r2x"]])
    stored = p.read["questions"][0]
    assert stored["question_id"] == qid("I3/1") and stored["asked_at"] == "2025-04-05T00:00:00.000000Z"
    assert (stored["n_cut"], stored["cut"]) == (2, want_cut)
    con = open_store(p.preps[qid("I3/1")].store)
    try:
        kept = {sha for (sha,) in con.execute("SELECT sha FROM commits")}
        touched = {sha for (sha,) in con.execute("SELECT DISTINCT sha FROM touches")}
    finally:
        con.close()
    assert len(kept) == 9 and not kept & set(want_cut) and not touched & set(want_cut)
    facts = _commit_facts(p)
    assert facts and not {f["sha"] for f in facts} & set(want_cut)
    assert leak_check(facts, standin.git_dir) == []
