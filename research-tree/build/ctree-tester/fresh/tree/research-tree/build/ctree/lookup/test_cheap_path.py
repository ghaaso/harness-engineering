"""The cheap path (piece 2.3a): the lookup's store side alone. Hand-made repository; run in ctree-counts:1 with
in-image.sh. Each test names the wrong version it catches."""
import posixpath

from lookup import Act, Entry, Manifest, lookup
from lookup.fake_store import FakeStore
from lookup.test_steps import NOW, SCRUB, E, ents, ids, repo  # noqa: F401  (a hand-made repository and its map)


def look(repo, entries, **kw):
    r, con = repo
    act = dict(kw.pop("act", None) or dict(path="pkg/a.py"))
    kind = act.pop("kind", "place")
    return lookup(Act(kind, str(r), NOW, **act), FakeStore(entries), con, scrubber=SCRUB, **kw)


def test_without_code_channels_there_is_no_span_candidate(repo):
    """Wrong version caught: the channels run and their candidates are dropped later (the cost stays), or only the
    headlines are hidden; also that the test can see spans at all (the same act with the channels on has them)."""
    act = dict(kind="command", command="python -m pytest tests/test_b.py beta alpha", cwd=str(repo[0]),
               text="beta alpha gamma")
    on = look(repo, [], act=act)
    off = look(repo, [], act=act, code_channels=False)
    assert any(c.what == "span" for c in on.others)
    assert not any(c.what == "span" for c in off.binding + off.others)
    assert not any("#" in i for i, _ in off.dropped)           # no span was even looked at


def test_entries_are_the_same_with_the_channels_off(repo):
    """Wrong version caught: the store side changed by the switch (an entry lost with the code channels)."""
    es = [E("x", places=("pkg/b.py",)), E("y", kind="finding", state="unconfirmed", places=("pkg/",))]
    act = dict(path="pkg/b.py")
    on, off = look(repo, es, act=act), look(repo, es, act=act, code_channels=False)
    assert ids(on.binding) == ids(off.binding) == ["x"]
    assert ids(ents(on.others)) == ids(off.others) == ["y"]


def test_a_relative_path_in_a_command_resolves_against_its_working_directory(repo):
    """Wrong version caught: the named path read as written (repository-relative), so a command run in a sub folder
    got no place and its binding entry never came (19 of 20 command events in the trial)."""
    r = repo[0]
    es = [E("x", kind="ruling", places=("tests/test_b.py",)), E("z", places=("pkg/b.py",), body_only=True)]
    res = look(repo, es, act=dict(kind="command", command="python ../tests/test_b.py", cwd=str(r / "pkg")),
               code_channels=False)
    assert res.question.places == ("tests/test_b.py",) and ids(res.binding) == ["x"]
    here = look(repo, es, act=dict(kind="command", command="cat b.py", cwd=str(r / "pkg")), code_channels=False)
    assert here.question.places == ("pkg/b.py",) and ids(here.binding) == ["z"]
    out = look(repo, es, act=dict(kind="command", command="cat ../../etc/passwd b.py", cwd=str(r / "pkg")),
               code_channels=False)
    assert out.question.places == ("pkg/b.py",)                # outside the repository: no place
