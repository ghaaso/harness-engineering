"""The planted token is in the clone and reachable from no question's base commit (row mb-FIX; DC 274-277; C57).

The break each test catches: the token missing from the clone (the leak test downstream would pass vacuously); the
token in a commit, tree or blob some question's base can reach, or in a question's own text or patch (then a replay
driver that reads only `base_commit` + `patch` would still show it, and the no-leak test could not tell a leak).
"""
import datetime as dt
import subprocess

from filefind.contract.standin import git_env

from .gitread import all_objects, batch, git, is_ancestor, objects_contents

TOKEN = b"STANDIN_FUTURE_TOKEN_7f3a9c51e2d84b06"  # written here by hand, not imported from the generator


def _token_commits(s):
    return [oid for oid, typ, body in all_objects(s) if typ == "commit" and TOKEN in body]


def test_token_is_in_the_clone(standin, tmp_path):
    # A plain local clone of the delivered bare repository (no network) holds the token: in one commit message and in
    # two blobs (calc/core.py's last line and calc/future.py), as written in standin_history for the `future` commit.
    clone = tmp_path / "clone"
    p = subprocess.run(["git", "clone", "-q", "--no-local", str(standin.git_dir), str(clone)],
                       env=git_env(tmp_path), capture_output=True)
    assert p.returncode == 0, p.stderr.decode()
    assert TOKEN.decode() in (clone / "calc" / "future.py").read_text()
    assert TOKEN.decode() in (clone / "calc" / "core.py").read_text()
    hits = {"commit": 0, "blob": 0, "tree": 0}
    for _oid, typ, body in all_objects(standin):
        if TOKEN in body:
            hits[typ] += 1
    assert hits == {"commit": 1, "blob": 2, "tree": 0}
    assert _token_commits(standin) == [standin.sha["future"]]


def test_token_reachable_from_no_question_base(standin):
    questions = standin.fixture.tables["questions"]
    assert len(questions) == 8
    (planted,) = _token_commits(standin)
    for q in questions:
        assert not is_ancestor(standin, planted, q.base_commit), q.question_id
        objs = objects_contents(standin, [q.base_commit])
        assert objs, q.question_id
        leaks = [(oid, typ) for oid, typ, body in objs if TOKEN in body]
        assert leaks == [], (q.question_id, leaks)


def test_token_in_no_question_input_and_nowhere_in_the_tables(standin):
    for q in standin.fixture.tables["questions"]:
        assert TOKEN.decode() not in q.text and TOKEN.decode() not in q.patch, q.question_id
    assert TOKEN not in standin.json_path.read_bytes()


def test_token_commit_is_later_than_every_question(standin):
    (planted,) = _token_commits(standin)
    (row,) = [m for m in standin.fixture.tables["mainline"] if m.sha == planted]
    # by hand: the latest question is E2/1, asked 2025-06-15 10:20 UTC; the planted commit lands 2025-08-01 09:00 UTC
    assert row.landed_at == dt.datetime(2025, 8, 1, 9, 0, tzinfo=dt.timezone.utc)
    assert max(q.asked_at for q in standin.fixture.tables["questions"]) == dt.datetime(
        2025, 6, 15, 10, 20, tzinfo=dt.timezone.utc)
    assert is_ancestor(standin, planted, git(standin, "rev-parse", "refs/heads/main").strip())


def test_batch_reader_sees_every_object_kind(standin):
    # guards the helper the two tests above rest on: a reachable set holds commits, trees and blobs
    kinds = {typ for _o, typ, _b in batch(standin, [standin.sha["init"], standin.sha["init"] + "^{tree}"])}
    assert kinds == {"commit", "tree"}
