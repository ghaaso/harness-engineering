"""Two runs of the generator give the same commit ids (row mb-FIX; spec M15 Units).

The break each test catches: a commit id, a patch text or a JSON byte that depends on when, where or by whom the
generator runs (the clock, the time zone, the caller's git configuration or GIT_* variables, dict or file order).
"""
from pathlib import Path

from filefind.contract.standin import build

from .gitread import git

CHECKED_IN = Path(__file__).with_name("standin.json")


def _refs(s) -> str:
    return git(s, "for-each-ref", "--format=%(objectname) %(refname)")


def _all_commits(s) -> list[str]:
    return git(s, "rev-list", "--all", "--date-order", "--reverse").splitlines()


def test_two_runs_same_commit_ids_and_bytes(tmp_path, monkeypatch, standin):
    # The second run happens in a hostile environment: another time zone and locale, the caller's git identity and
    # dates set, and a user configuration that changes diff output (prefixes) and line endings if it were read.
    home = tmp_path / "home"
    home.mkdir()
    (home / ".gitconfig").write_text(
        "[user]\n\tname = Someone Else\n\temail = else@example.invalid\n"
        "[init]\n\tdefaultBranch = trunk\n[core]\n\tautocrlf = true\n\tabbrev = 7\n"
        "[diff]\n\tnoprefix = true\n\tmnemonicPrefix = true\n\trenames = copies\n")
    monkeypatch.setenv("HOME", str(home))
    monkeypatch.setenv("TZ", "Asia/Kathmandu")
    monkeypatch.setenv("LANG", "de_DE.UTF-8")
    monkeypatch.setenv("GIT_AUTHOR_NAME", "Someone Else")
    monkeypatch.setenv("GIT_AUTHOR_DATE", "2001-01-01T00:00:00+0545")
    monkeypatch.setenv("GIT_COMMITTER_DATE", "2001-01-01T00:00:00+0545")
    monkeypatch.setenv("GIT_CONFIG_PARAMETERS", "'diff.noprefix'='true'")
    second = build(tmp_path / "second")

    assert second.sha == standin.sha
    assert _refs(second) == _refs(standin)
    assert _all_commits(second) == _all_commits(standin)
    assert second.json_path.read_bytes() == standin.json_path.read_bytes()


def test_build_equals_the_checked_in_file(standin):
    # The file other units read without building: it must be what the generator makes, byte for byte.
    assert standin.json_path.read_bytes() == CHECKED_IN.read_bytes()


def test_ids_are_full_and_distinct(standin):
    # 22 commits written by hand in standin_history.COMMITS; each gets its own 40-hex id. r1/r1x and r2/r2x hold the
    # same change and author but differ in parent and committer time, so their ids differ.
    ids = list(standin.sha.values())
    assert len(ids) == 22
    assert len(set(ids)) == 22
    assert all(len(i) == 40 for i in ids)
    assert standin.sha["r1"] != standin.sha["r1x"] and standin.sha["r2"] != standin.sha["r2x"]


def test_a_second_build_into_a_used_folder_refuses(standin):
    import pytest
    with pytest.raises(FileExistsError):
        build(standin.dest)
