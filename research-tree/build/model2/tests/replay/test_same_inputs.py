"""Same inputs (plan row C58; DC 278: "inputs built from a clone cut at base_commit equal inputs built from the full
clone"; spec M15 point 4: the rows, the text handed to the encoder for every span and commit and each question's record
are byte-equal after sorting; vectors are not compared).

The breaks these tests catch:
- any input that depends on what the full clone holds beyond the base commit (a later commit, a ref, a tag): the
  cut clone cannot give it, so the bytes differ;
- any input that depends on the clone's own git configuration (rename detection, the rename limit, the diff
  algorithm): the cut clone is made with none;
- a cut that is not a cut (a copy of everything), which would make the comparison vacuous.
"""
import shutil
import subprocess

import pytest

from filefind.contract.standin import git_env
from filefind.replay import GIT_DEFAULT_RENAMES, QuestionInput, cut_clone, input_bytes, input_rows, replay

from . import histories as H

TOKEN = b"STANDIN_FUTURE_TOKEN_7f3a9c51e2d84b06"
QIDS = ["C1/1", "C2/1", "C2/2", "E1/1", "E2/1", "I1/1", "I2/1", "I3/1"]
# commits reachable from each base, counted by hand in test_no_leak.REACHABLE's comment
N_REACHABLE = {"C2/1": 1, "C2/2": 1, "C1/1": 4, "I1/1": 7, "I2/1": 7, "I3/1": 11, "E1/1": 12, "E2/1": 14}


def _bytes(git_dir, q, cfg):
    return input_bytes(replay(git_dir, QuestionInput.from_row(q), GIT_DEFAULT_RENAMES), cfg)


def _objects(git_dir, home):
    p = subprocess.run(["git", f"--git-dir={git_dir}", "cat-file", "--batch-all-objects", "--batch"],
                       env=git_env(home), capture_output=True)
    assert p.returncode == 0, p.stderr.decode()
    return p.stdout


def _commit_count(git_dir, home):
    p = subprocess.run(["git", f"--git-dir={git_dir}", "cat-file", "--batch-all-objects", "--batch-check"],
                       env=git_env(home), capture_output=True)
    assert p.returncode == 0, p.stderr.decode()
    return sum(1 for line in p.stdout.decode().splitlines() if line.split()[1] == "commit")


@pytest.mark.parametrize("qid", QIDS)
def test_cut_clone_and_full_clone_give_the_same_bytes(standin, cfg, questions, tmp_path, qid):
    q = questions[qid]
    cut = cut_clone(standin.git_dir, q.base_commit, tmp_path / "cut")
    # the cut is a cut: exactly the reachable commits, and the planted token in none of its objects
    assert _commit_count(cut, tmp_path) == N_REACHABLE[qid]
    assert TOKEN not in _objects(cut, tmp_path)
    full = _bytes(standin.git_dir, q, cfg)
    assert _bytes(cut, q, cfg) == full


def test_the_rows_cover_what_point_4_names(standin, cfg, questions):
    # E1/1 (base late): every kind of row M15 point 4 names that exists at this unit is present, so the byte
    # comparison above is over them. By hand: late's tree has 60 paths (60 at merge1; + calc/fmt.py from shift = 61;
    # calc/cli.py renamed to calc/command.py in r1x = 61; docs/guide.md deleted in r2x = 60), and 12 commits.
    rows = input_rows(replay(standin.git_dir, QuestionInput.from_row(questions["E1/1"]), GIT_DEFAULT_RENAMES), cfg)
    kinds = {}
    for line in rows:
        kind = line.split('"t":"', 1)[1].split('"', 1)[0]
        kinds[kind] = kinds.get(kind, 0) + 1
    assert kinds["question"] == 1
    assert kinds["file"] == 60
    assert kinds["parsed"] == 60
    assert kinds["commit"] == 12
    assert {"span", "encoder_text", "touch", "import", "ref"} <= set(kinds)
    enc_commit = [x for x in rows if x.startswith('{"id":') and '"of":"commit"' in x]
    assert len(enc_commit) == 12


def test_the_clones_own_configuration_changes_nothing(standin, cfg, questions, tmp_path):
    # A full clone whose configuration turns rename detection off, sets the rename limit to 1 and asks for another
    # diff algorithm. E1/1's history holds the rename calc/cli.py -> calc/command.py (r1x), which each of these would
    # change in git's porcelain output.
    q = questions["E1/1"]
    cut = cut_clone(standin.git_dir, q.base_commit, tmp_path / "cut")
    clean = _bytes(cut, q, cfg)
    full = tmp_path / "full"
    shutil.copytree(standin.git_dir, full)
    for k, v in [("diff.renames", "false"), ("diff.renameLimit", "1"), ("diff.algorithm", "patience"),
                 ("core.quotePath", "true"), ("diff.noprefix", "true")]:
        p = subprocess.run(["git", f"--git-dir={full}", "config", k, v], env=git_env(tmp_path), capture_output=True)
        assert p.returncode == 0, p.stderr.decode()
    assert _bytes(full, q, cfg) == clean
    rename = [x for x in input_rows(replay(full, QuestionInput.from_row(q), GIT_DEFAULT_RENAMES), cfg)
              if x.startswith('{"added"') and '"change":"R"' in x]
    # by hand: r1x (against squash4) renames calc/cli.py to calc/command.py and changes line 7: one line in, one out
    assert len(rename) == 1
    assert '"old_path":"calc/cli.py"' in rename[0] and '"path":"calc/command.py"' in rename[0]
    assert '"added":1' in rename[0] and '"removed":1' in rename[0]
    assert f'"commit":"{standin.sha["r1x"]}"' in rename[0] and f'"parent":"{standin.sha["squash4"]}"' in rename[0]


def test_the_clones_rename_limit_changes_nothing(cfg, tmp_path):
    # git's diff-tree reads diff.renameLimit from the repository's configuration (checked in the image: with the limit
    # at 1, two inexact renames in one commit come out as two deletions and two additions). The stand-in has one
    # rename per commit, so this history, written by hand, has two: c1 moves x1 -> y1 and x2 -> y2, each with one line
    # added (20 lines -> 21: similarity above 50 %), then the planted commit P.
    x1 = "".join(f"first {k}\n" for k in range(20))
    x2 = "".join(f"second {k}\n" for k in range(20))
    h = H.History(
        commits=[("c0", [], "start\n", {}), ("c1", ["c0"], "move\n", {}),
                 ("P", ["c1"], f"plant {H.TOKEN}\n", {})],
        trees={"c0": {"x1.txt": x1, "x2.txt": x2},
               "c1": {"y1.txt": x1 + "more\n", "y2.txt": x2 + "more\n"},
               "P": {"y1.txt": x1 + "more\n", "y2.txt": x2 + "more\n", "future.py": f"# {H.TOKEN}\n"}},
        before=["c0", "c1"], refs={"refs/heads/main": "P"}, base="c1", patch_target=None, patch_paths=[])
    full, sha = H.write(h, tmp_path / "full")
    p = subprocess.run(["git", f"--git-dir={full}", "config", "diff.renameLimit", "1"], env=git_env(tmp_path),
                       capture_output=True)
    assert p.returncode == 0, p.stderr.decode()
    q = QuestionInput(question_id="gh-1/C2/1", kind="change", text="t", asked_at="2025-01-01T00:00:00.000000Z",
                      base_commit=sha["c1"], patch="")
    cut = cut_clone(full, sha["c1"], tmp_path / "cut")
    r = replay(full, q, GIT_DEFAULT_RENAMES)
    assert input_bytes(r, cfg) == input_bytes(replay(cut, q, GIT_DEFAULT_RENAMES), cfg)
    moved = sorted((t.old_path, t.path, t.change, t.added, t.removed) for t in r.touches if t.commit == sha["c1"])
    assert moved == [("x1.txt", "y1.txt", "R", 1, 0), ("x2.txt", "y2.txt", "R", 1, 0)]
