"""Set points (piece 3a.2, unit ct-setpoints): a bounded step toward where the two errors' costs meet, a dead band,
frozen during a comparison, the same inputs giving the same step, and the store reading its own. Hand-made journals and
outcome logs only. Each test names the wrong versions it catches."""
import json

from store import setpoints as sp
from store.journal import JournalStore
from store.journal_iface import FakeJournal


def outcomes(d, recs):
    d.mkdir(parents=True, exist_ok=True)
    (d / "outcome.jsonl").write_text("".join(json.dumps({"offered": r}) + "\n" for r in recs))
    return str(d)


def item(i="e", form="headline", chars=100, labels=()):
    return {"id": i, "form": form, "chars": chars, "labels": list(labels)}


def put(out, **values):
    out.mkdir(parents=True, exist_ok=True)
    (out / sp.FILE).write_text(json.dumps({"values": values, "steps": []}))


def test_the_starts_are_verdict_2_7s_and_quiet_logs_move_nothing(tmp_path):
    """Wrong versions caught: start values not VERDICT-2.7's; a move with no error counted on either side; a set point
    with no counted pair moved."""
    v = sp.values(None)
    assert (v["budget_chars"], v["witnesses"], v["contest_at"], v["rarity"], v["score_floor"]) == (9000, 1, 1, 0.001, None)
    rep = sp.step(FakeJournal(), str(tmp_path / "up"), outcomes(tmp_path / "log", [[item(chars=5108, form="whole")]]))
    assert rep["moves"] == {} and rep["rows"]["budget_chars"]["why"] == "no error counted on either side"
    assert rep["rows"]["rarity"]["why"].startswith("start value only")


def test_a_step_moves_by_at_most_its_bound_toward_the_costlier_side_and_not_inside_the_dead_band(tmp_path):
    """Wrong versions caught: a step proportional to the gap; a move toward the cheaper side; no limit; no dead band."""
    out = tmp_path / "up"
    put(out, budget_chars=4000)
    many_left = [[item(form="left", chars=0)] * 50]
    assert sp.step(FakeJournal(), str(out), outcomes(tmp_path / "a", many_left))["values"]["budget_chars"] == 4900
    full = [[item(chars=1000)] * 5] * 40                            # 40 deliveries packed past budget - bound
    assert sp.step(FakeJournal(), str(out), outcomes(tmp_path / "b", full))["values"]["budget_chars"] == 4000
    put(out, budget_chars=2000)
    assert sp.step(FakeJournal(), str(out), outcomes(tmp_path / "b", full))["values"]["budget_chars"] == 2000
    put(out, budget_chars=4000)
    near = [[item(form="left", chars=0)] * 10 + [item(chars=3500), item(chars=100)] * 4]   # 10 low against 8 high
    rep = sp.step(FakeJournal(), str(out), outcomes(tmp_path / "c", near))
    assert rep["values"]["budget_chars"] == 4000 and rep["rows"]["budget_chars"]["why"] == "inside the dead band"


def test_witnesses_move_on_their_own_pair(tmp_path):
    """Wrong versions caught: hints of entries that settled counted as wrong bindings (or the reverse); the owner's
    word counted as a program witness."""
    j = FakeJournal()
    a = j.file(kind="finding", claim="right one", places=["a.py"], job="j", session="s")
    j.record("witnessed", a, by="check", ref="c")
    b = j.file(kind="finding", claim="wrong one", places=["b.py"], job="j", session="s")
    j.record("witnessed", b, by="use", ref="u")
    j.record("against", b, by="correction", ref="r", because="it was wrong")
    out = tmp_path / "up"
    put(out, witnesses=2)
    hints = [[item(a, labels=["hint"])]] * 5
    assert sp.step(j, str(out), outcomes(tmp_path / "h", hints))["values"]["witnesses"] == 1
    put(out, witnesses=1)
    wrong = [[item(b, form="whole")]] * 5 + [[item(b, labels=["hint"])]] * 5     # a wrong entry's hints are not right ones
    assert sp.step(j, str(out), outcomes(tmp_path / "w", wrong))["values"]["witnesses"] == 2


def test_frozen_a_step_moves_nothing_and_writes_nothing(tmp_path):
    """Wrong versions caught: the freeze ignored; the freeze honoured by the values but the file rewritten."""
    out = tmp_path / "up"
    put(out, budget_chars=4000)
    before = (out / sp.FILE).read_bytes()
    rep = sp.step(FakeJournal(), str(out), outcomes(tmp_path / "a", [[item(form="left", chars=0)] * 50]), freeze=True)
    assert rep["frozen"] and rep["moves"] == {} and rep["values"]["budget_chars"] == 4000
    assert (out / sp.FILE).read_bytes() == before


def test_the_same_inputs_give_the_same_set_points(tmp_path):
    """Wrong version caught: a step that depends on the clock or the folder (the file's bytes differ)."""
    got = []
    for k in "xy":
        out = tmp_path / k / "up"
        put(out, budget_chars=4000)
        sp.step(FakeJournal(), str(out), outcomes(tmp_path / k / "log", [[item(form="left", chars=0)] * 9]))
        got.append((out / sp.FILE).read_text())
    assert got[0] == got[1] and json.loads(got[0])["values"]["budget_chars"] == 4900


def test_the_store_reads_its_own_set_points(tmp_path):
    """Wrong version caught: the journal's fold keeps the module's start values whatever the home's file says."""
    home = tmp_path / "home"
    j = JournalStore(home, create=True)
    e = j.file(kind="finding", claim="one witness", places=["a.py"], job="j", session="s")
    j.record("witnessed", e, by="check", ref="c")
    assert JournalStore(home).get(e).state == "settled"
    put(home / "upkeep", witnesses=2)
    assert JournalStore(home).get(e).state == "unconfirmed"
    assert sp.config_keys(str(home / "upkeep")) == {"budget_chars": 9000, "handover_chars": 9000}
