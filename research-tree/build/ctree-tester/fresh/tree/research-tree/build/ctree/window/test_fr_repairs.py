"""Unit FR (the session tree tester, stage 0): the three repairs of D1 point 2 (i) of the tester's plan, and the place a
program records at a step boundary. Each test names the wrong version it catches. Run in d2-embed-gpu:4 with the
network off (fresh/BUILT.md has the command)."""
import json
import os

import pytest

import maps.core  # noqa: F401  (first, as in her tests)
from hook import core, place
from hook.test_place import WITNESS_OK, claim, commit, setup
from lookup.scrub import Scrubber
from maps.test_maps import git
from store.entry import make_gate
from store.feed import on_place_commit
from store.journal_iface import FakeJournal
from window import packet
from window.test_packet import NOTE, NOW, SCRUB, STATE, rows, store

JUDGE = "JUDGE-ONLY-check-7f3a"
OPENING = "# The job\n\nYou build a small library.\n\nStanding rules:\n1. never add a dependency\n2. keep the API stable\n"
JUDGED = dict(STATE, places=[dict(p, done_test={"file": f"checks/{JUDGE}.mjs"}) for p in STATE["places"]])


def fresh(tmp_path, opening=OPENING, budget=packet.BUDGET, state=JUDGED, note=None):
    return packet.build(state, store(tmp_path, rows()), note=note, budget=budget, scrub=SCRUB, now=NOW,
                        opening=opening)


# ---- (a) the start carries the opening instructions

def test_the_opening_comes_first_whole_and_outside_the_tree_budget(tmp_path):
    """Wrong versions: the packet as the only start (B-4); the opening cut to fit the budget, or squeezing the store's
    part out; the opening after the state (read as one more open item)."""
    long_open = OPENING + "x" * 5_000
    p = fresh(tmp_path, opening=long_open, budget=3_000)
    assert p.text.startswith(long_open.strip()) and "opening" in p.parts
    rest = p.text[len(long_open.strip()) + 2:]
    assert len(rest) <= 3_000 and rest.startswith("[session tree] Start")
    assert "store" in p.parts and fresh(tmp_path, opening=None, budget=3_000).ids == p.ids    # same tree part


def test_without_an_opening_the_packet_is_as_before(tmp_path):
    """Wrong version: an empty opening block, or the part named when no opening was given."""
    p = fresh(tmp_path, opening="  \n")
    assert "opening" not in p.parts and p.text.startswith("[session tree]")


# ---- (b) no judge input

@pytest.mark.parametrize("note", [None, NOTE])
def test_no_done_test_reaches_a_start_or_a_hand_over(tmp_path, note):
    """Wrong version: the open item's next step quoting the place's done test or 'the job's done check' (T-6: the
    judge's check handed to the window)."""
    t = fresh(tmp_path, note=note).text
    assert JUDGE not in t and "test passes" not in t and "done check" not in t and "done_test" not in t
    assert "- P2 (open): builds the printer Next: build it." in t


def test_with_the_witness_run_off_the_landing_invalidates_and_runs_no_test(tmp_path):
    """Wrong versions: a test result settling entries at a place commit (judge input into the store's states, hence into
    what is binding in a start); the switch also stopping the invalidation (B-5: a fact made false stays valid)."""
    from store.test_feed import SPEC, fin
    j = FakeJournal()
    used = fin(j, "util has one function")

    def no_run(*a):
        raise AssertionError("the test run was called")
    rep = on_place_commit(j, make_gate("tested", j, Scrubber(())), str(tmp_path), "0" * 40, arm="tested",
                          delivered=(used,), run=no_run, spec=SPEC, invalidate=False, witness_run=False)
    assert rep["witness"] == "off" and rep["ok"] is None and rep["witnessed"] == []
    assert j.marks(used).state == "unconfirmed" and j.marks(used).witnesses == ()


def test_the_config_switch_reaches_the_landing(tmp_path, monkeypatch):
    """Wrong version: Config.witness_run read nowhere (the server's landing runs the job's tests anyway)."""
    from hook.fixture import make_repo
    repo = make_repo(tmp_path, monkeypatch)
    cfg, j = setup(tmp_path, repo, "tested", witness_run=False)
    sha = commit(repo[0], "step S1 done")
    code, out = place.command(cfg, core._store(cfg), "place", ["S1", sha, "copy-1"], "", {})
    assert code == 0, out
    land = [json.loads(x) for x in open(os.path.join(cfg.log_dir, "landing.jsonl"))]
    rep = land[-1]["report"]
    assert rep["witness"] == "off" and rep["ok"] is None and rep["passed"] == 0 and rep["witnessed"] == []
    assert "invalidated" in rep and WITNESS_OK["cmd"]          # her witness spec was set, and not run


# ---- (c) no claim true only of the old window

def test_a_fresh_start_claims_nothing_of_a_last_window(tmp_path):
    """Wrong versions: 'the last window reached its line; this packet replaces it' or 'In flight: not known (the last
    window's note: no note)' in a start that had no last window (B-3)."""
    p = fresh(tmp_path)
    t = p.text.lower()
    assert "last window" not in t and "reached its line" not in t and "replaces it" not in t and "in flight" not in t
    assert "note" not in p.parts and p.note_refused is None


def test_a_hand_over_after_a_line_keeps_her_wording(tmp_path):
    """Wrong version: the repair changing the relay's hand-over, where the last window did reach its line."""
    p = fresh(tmp_path, note=NOTE, opening=None)
    assert "The last window reached its line" in p.text and "In flight (the last window's note)" in p.text
    q = fresh(tmp_path, note="", opening=None)
    assert "In flight: not known (the last window's note: no note)." in q.text and q.note_refused == "no note"


def test_the_command_line_makes_a_fresh_start_from_the_config(tmp_path, monkeypatch):
    """Wrong versions: --note still required (no fresh start from the command line); the config's opening not read; a
    named opening that is missing left out silently."""
    from hook.fixture import make_repo, write_jsonl
    root, mp = make_repo(tmp_path, monkeypatch)
    st = write_jsonl(tmp_path / "store.jsonl", rows())
    (tmp_path / "state.json").write_text(json.dumps(JUDGED))
    (tmp_path / "opening.md").write_text(OPENING)
    cfgp = tmp_path / "config.json"
    base = {"root": root, "map": mp, "store": st, "log_dir": str(tmp_path / "log"), "state": str(tmp_path / "state.json")}
    cfgp.write_text(json.dumps(dict(base, opening=str(tmp_path / "opening.md"))))
    out = tmp_path / "start.md"
    s = packet.main(["--config", str(cfgp), "--sid", "fresh-9", "--out", str(out)])
    t = out.read_text()
    assert t.startswith(OPENING.strip()) and s["note"] == "none (a fresh start)" and "opening" in s["parts"]
    assert JUDGE not in t and "last window" not in t
    assert (tmp_path / "log" / "fresh-9.handover").exists()
    cfgp.write_text(json.dumps(dict(base, opening=str(tmp_path / "missing.md"))))
    with pytest.raises(OSError):
        packet.main(["--config", str(cfgp), "--sid", "fresh-10", "--out", str(out)])


# ---- the place a program records (the runner's `file`)

def test_a_program_place_leaves_the_history_as_it_is_and_lets_a_copy_file(tmp_path, monkeypatch):
    """Wrong versions: a place only by a commit with a boundary subject (the job's history changed by the tree); a place
    at a commit that does not exist; the same place recorded twice; the entry settled by a witness."""
    from hook.fixture import make_repo
    repo = make_repo(tmp_path, monkeypatch)
    root = repo[0]
    cfg, j = setup(tmp_path, repo, "tested", witness_run=False, boundary="(?!x)x")
    sha = commit(root, "add the parser")
    before = (git(root, "rev-list", "--count", "HEAD"), git(root, "rev-parse", "HEAD"), git(root, "status", "--short"))
    assert place.command(cfg, core._store(cfg), "file", [], claim(), {})[0] == 1             # no place yet
    assert place.command(cfg, core._store(cfg), "place", ["S1", "f" * 40], "", {})[0] == 1   # no such commit
    code, out = place.command(cfg, core._store(cfg), "place", ["S1", sha, "copy-1"], "", {})
    assert code == 0 and out.startswith("place S1 recorded")
    assert place.command(cfg, core._store(cfg), "place", ["S1", sha, "copy-1"], "", {})[1].startswith("place S1 is already")
    assert len(place.places(cfg)) == 1 and place.places(cfg)[0]["session"] == "copy-1"
    code, out = place.command(cfg, core._store(cfg), "file", [], claim(), {})
    assert code == 0 and out.startswith("filed ks-") and "(unconfirmed)" in out, out
    after = (git(root, "rev-list", "--count", "HEAD"), git(root, "rev-parse", "HEAD"), git(root, "status", "--short"))
    assert after == before
    eid = out.split()[1]
    assert core._store(cfg).get(eid).state == "unconfirmed"
