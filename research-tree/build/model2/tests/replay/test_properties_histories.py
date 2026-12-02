"""Properties of the replay driver over generated histories (row mb-REPLAY: "property tests over generated histories").

The property forms (invariant, oracle) follow the property-based-testing skill of Trail of Bits (trailofbits/skills,
CC-BY-SA-4.0), read as reference text. Hypothesis is the build's own (wheels.lock); no example database is kept.

Each generated history has a planted commit holding a token, and commits after it; the question's base is drawn from
the commits before it, and its patch (when drawn) is the difference between the base and another such commit on drawn
paths. The breaks caught:
- no leak: the token, the planted commit or a later commit in any input row;
- same inputs: rows from a clone cut at the base differ from rows from the full clone, whose own configuration turns
  rename detection off, sets the rename limit to 1 and asks for another diff algorithm (histories hold up to two moves
  in one commit, so the limit matters);
- history oracle: a commit missing or extra against the model's own ancestor walk, or wrong parents;
- tree oracle: a file missing, extra or with other bytes against the model's tree at the base with the patch's paths
  taken from the target (the patch skipped, applied to the wrong files, or the answer used instead);
- touches oracle: a commit-parent pair whose touched paths are not the model's changed paths, or whose line counts
  break "added - removed = the change in the number of lines".
"""
import tempfile
from pathlib import Path

from hypothesis import HealthCheck, event, given, settings
from hypothesis import strategies as st

from filefind.parse.spans import ParseConfig
from filefind.replay import QuestionInput, RenameConfig, cut_clone, input_bytes, replay

from . import histories as H

SETTINGS = settings(max_examples=200, deadline=None, database=None,
                    suppress_health_check=[HealthCheck.too_slow, HealthCheck.data_too_large])


@st.composite
def parse_configs(draw):
    n = draw(st.integers(1, 30))
    return ParseConfig(window_lines=n, window_overlap=draw(st.integers(0, n - 1)),
                       token_counter=lambda t: len(t.split()))


@st.composite
def rename_configs(draw):
    return RenameConfig(threshold=f"{draw(st.integers(1, 100))}%", limit=draw(st.integers(0, 2000)))


def _setup(h, tmp):
    git_dir, sha = H.write(h, tmp / "full")
    patch = H.patch_text(h, git_dir, sha, tmp / "full" / "home")
    q = QuestionInput(question_id="gh-1/C2/1", kind="change", text="a question with no future in it",
                      asked_at="2025-01-01T00:00:00.000000Z", base_commit=sha[h.base], patch=patch)
    return git_dir, sha, q


def _lines(s: str) -> int:
    return s.count("\n")


@SETTINGS
@given(h=H.histories(), cfg=parse_configs(), ren=rename_configs())
def test_no_leak_and_same_inputs_on_any_history(h, cfg, ren):
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        git_dir, sha, q = _setup(h, tmp)
        # the full clone's own configuration is hostile; the cut clone has none
        for k, v in [("diff.renames", "false"), ("diff.renameLimit", "1"), ("diff.algorithm", "patience")]:
            H.git(git_dir, tmp / "full" / "home", "config", k, v)
        full = input_bytes(replay(git_dir, q, ren), cfg)
        assert H.TOKEN.encode() not in full
        for label in sha:
            if label not in h.before:  # P and the commits after it
                assert sha[label].encode() not in full, label
        cut = cut_clone(git_dir, sha[h.base], tmp / "cut")
        assert input_bytes(replay(cut, q, ren), cfg) == full


@SETTINGS
@given(h=H.histories())
def test_history_tree_and_touches_match_the_model(h):
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        git_dir, sha, q = _setup(h, tmp)
        r = replay(git_dir, q, RenameConfig(threshold="50%", limit=1000))
        event(f"commits {len(r.commits)}")
        event("merge" if any(len(c.parents) > 1 for c in r.commits) else "no merge")
        event("rename" if any(t.change == "R" for t in r.touches) else "no rename")
        event("patch" if q.patch else "no patch")
        label_of = {v: k for k, v in sha.items()}
        parents = {c[0]: c[1] for c in h.commits}

        # history: exactly the model's ancestors of the base, each with its parents in order
        assert {label_of[c.sha] for c in r.commits} == h.ancestors(h.base)
        for c in r.commits:
            assert [label_of[p] for p in c.parents] == parents[label_of[c.sha]]

        # tree: the base's tree with the patch's paths taken from the target
        assert {f.path: f.data.decode() for f in r.files} == h.expected_files()
        assert all(f.mode == "100644" and not f.binary for f in r.files)

        # touches: per commit and parent, the model's changed paths, and the line counts' net change
        by_pair = {}
        for t in r.touches:
            by_pair.setdefault((t.commit, t.parent), []).append(t)
        for c in r.commits:
            new = h.trees[label_of[c.sha]]
            for p in c.parents or (None,):
                old = h.trees[label_of[p]] if p else {}
                rows = by_pair.get((c.sha, p), [])
                changed = {x for x in set(old) | set(new) if old.get(x) != new.get(x)}
                assert {x for t in rows for x in (t.path, t.old_path) if x} == changed
                for t in rows:
                    before = old.get(t.old_path or t.path, "") if t.change != "A" else ""
                    after = new.get(t.path, "") if t.change != "D" else ""
                    assert t.added - t.removed == _lines(after) - _lines(before), t
        assert set(by_pair) <= {(c.sha, p) for c in r.commits for p in (c.parents or (None,))}
