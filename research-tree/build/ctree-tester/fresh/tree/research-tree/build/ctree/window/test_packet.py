"""The hand-over packet (piece 3a.1, unit ct-packet): T2, the start packet, from the job's state file, the store
through lookup.deliver and the session's checked note, within 9,000 characters; seeded so that the fresh window gets
it exactly once. Hand-made store and state; run in ctree-counts:1 with in-image.sh. Each test names the wrong
version it catches."""
import datetime as dt
import json

import pytest

from hook.fixture import entry, write_jsonl
from lookup.scrub import Scrubber
from store.jsonl import JsonlStore
from window import packet

NOW = dt.datetime(2026, 12, 9, 12, 0, tzinfo=dt.timezone.utc)
STATE = {"job": "fixture job", "run": "E1", "next": ["P2", "P3"],
         "places": [{"id": "P1", "status": "done", "commit": "abc1234", "entries": ["e-p1"], "builds": "the parser"},
                    {"id": "P2", "status": "open", "entries": [], "builds": "the printer",
                     "done_test": {"unittest": "tests.test_printer"}},
                    {"id": "P3", "status": "open", "entries": [], "builds": "the cli"}]}
NOTE = "step: printer half done, tests red\nnext: finish fmt_row in printer.py\nfiles: printer.py, tests/test_printer.py\n"
SCRUB = Scrubber(())


def store(tmp_path, rows):
    return JsonlStore.load(write_jsonl(tmp_path / "store.jsonl", rows))


def rows(big=0):
    return [entry("e-p1", kind="finding", state="unconfirmed", claim="the parser keeps comments", places=["parser.py"]),
            entry("r-all", kind="ruling", claim="never add a dependency", body="the job runs offline" + "x" * big,
                  places=["."]),
            entry("r-local", kind="ruling", claim="a ruling at one file only", places=["cli.py"]),
            entry("f-all", kind="finding", state="unconfirmed", claim="an unconfirmed note at the root", places=["."])]


def build(tmp_path, note=NOTE, budget=packet.BUDGET, big=0, state=STATE):
    return packet.build(state, store(tmp_path, rows(big)), note=note, budget=budget, scrub=SCRUB, now=NOW)


def test_the_packet_holds_range_open_items_binding_everywhere_and_the_note(tmp_path):
    """Wrong versions caught: the hand-over of 2.3 alone (done places' entries, no range or open items); a ruling at one
    file carried as binding everywhere; the note dropped."""
    p = build(tmp_path)
    t = p.text
    assert "P2" in t and "P3" in t and "the printer" in t                                   # range and open items
    assert "tests.test_printer" not in t and "test passes" not in t and "done check" not in t  # FR (b): no judge input
    assert "P1" in t and "abc1234" in t                                                     # what is done
    assert "## ruling r-all" in t and "the job runs offline" in t                           # binding everywhere, whole
    assert "e-p1" in t                                                                      # what the done places filed
    assert "r-local" not in t                                                               # a key brings that one
    assert "printer half done" in t and "fmt_row" in t
    assert p.ids[:1] == ("r-all",) and set(p.ids) >= {"r-all", "e-p1"}
    assert set(p.parts) == {"state", "store", "note"}
    assert len(t) <= packet.BUDGET and not p.over


@pytest.mark.parametrize("budget", [600, 900, 1500, 3000, 9000])
def test_the_packet_never_exceeds_its_budget(tmp_path, budget):
    """Wrong version caught: the state part and the note added after deliver's budget was spent on the whole."""
    many = dict(STATE, places=STATE["places"] + [{"id": f"Q{i}", "status": "open", "builds": "y" * 300} for i in range(60)])
    p = build(tmp_path, budget=budget, state=many)
    assert len(p.text) <= budget and not p.over


def test_a_lone_binding_entry_longer_than_the_budget_goes_whole_and_alone(tmp_path):
    """Wrong versions caught: the binding entry cut to fit; dropped for good (it binds everywhere and no key brings it);
    or sent beside other entries over the budget."""
    p = build(tmp_path, big=12_000)
    assert p.over and "x" * 12_000 in p.text and len(p.text) > packet.BUDGET
    store_part = p.text[p.text.index("## ruling r-all"):]
    assert "e-p1" not in store_part and p.ids == ("r-all",)


def test_binding_entries_that_do_not_fit_wait_for_the_hook(tmp_path):
    """Wrong version caught: overflow lost (deliver's 'continue in the next delivery' then false)."""
    big = [entry(f"r-{i}", kind="ruling", claim=f"rule {i}", body="b" * 2000, places=["."]) for i in range(8)]
    p = packet.build(STATE, store(tmp_path, big), note=NOTE, scrub=SCRUB, now=NOW)
    assert len(p.text) <= packet.BUDGET and p.overflow
    assert {i for i, _ in p.overflow} | set(p.ids) == {f"r-{i}" for i in range(8)}


@pytest.mark.parametrize("note,ok", [
    (NOTE, True),
    ("step: x\nnext: y\n", True),
    ("next: y\n", False),                                     # no step
    ("step: x\n", False),                                     # no next
    ("step: x\nnext: y\nwhy: z\n", False),                    # a key outside the form
    ("step: x\nstep: x2\nnext: y\n", False),                  # a key twice
    ("step: \nnext: y\n", False),                             # empty
    ("step: x\nnext: " + "y" * 2000 + "\n", False),           # too long
    ("Here is my note. step: x next: y", False),              # prose
    ("", False), (None, False),
])
def test_the_note_is_checked_for_form(note, ok):
    """Wrong version caught: any text accepted as the step in flight (a session's prose would fill the packet)."""
    fields, why = packet.check_note(note)
    assert (fields is not None) == ok and (why is None) == ok


def test_a_refused_note_is_left_out_and_said(tmp_path):
    p = build(tmp_path, note="I was working on the printer and it mostly works.")
    assert "working on the printer" not in p.text and p.note_refused and "note" in p.parts


def test_the_note_is_scrubbed(tmp_path):
    """Wrong version caught: the session's text added unscrubbed (the store's text is; the note must be too)."""
    p = packet.build(STATE, store(tmp_path, rows()), note="step: use key s3cr3t-value-123\nnext: y\n",
                     scrub=Scrubber(["s3cr3t-value-123"]), now=NOW)
    assert "s3cr3t-value-123" not in p.text


def test_a_fresh_window_gets_the_packet_exactly_once(tmp_path, monkeypatch):
    """Wrong versions caught: the hook's own hand-over (2.3) repeating the handed entries at the first prompt; the
    packet's entries delivered again at the first touch of their place (the window holds them); overflow not queued."""
    from hook import Config, handle, place
    from hook.fixture import event, make_repo, t_prompt
    from hook.manifest import held
    root, mp = make_repo(tmp_path, monkeypatch)
    big = rows() + [entry(f"r-{i}", kind="ruling", claim=f"rule {i}", body="b" * 2000, places=["."]) for i in range(6)]
    st = write_jsonl(tmp_path / "store.jsonl", big)
    sp = tmp_path / "state.json"
    sp.write_text(json.dumps(STATE))
    cfg = Config(root=root, map=mp, store=st, log_dir=str(tmp_path / "log"), state=str(sp), arm="latest")
    p = packet.build(STATE, JsonlStore.load(st), note=NOTE, scrub=SCRUB, now=NOW)
    assert p.overflow
    packet.seed(cfg.log_dir, "fresh-1", p)
    packet.seed(cfg.log_dir, "fresh-1", p)                                          # seeding twice changes nothing
    assert held(f"{cfg.log_dir}/fresh-1.jsonl", 0)[0] == frozenset(p.ids)
    ev = event("UserPromptSubmit", transcript=str(tmp_path / "none.jsonl"), root=root, prompt=p.text)
    ev["session_id"] = "fresh-1"
    h = place.handover(ev, cfg, JsonlStore.load(st), SCRUB, NOW)
    assert h.ids == () and h.text == ""                                           # 2.3's hand-over: not again
    out = handle(ev, cfg)
    text = (out or {}).get("hookSpecificOutput", {}).get("additionalContext", "")
    assert p.ids and not [i for i in p.ids if f" {i}:" in text]                    # held: not again
    waiting = {i for i, _ in p.overflow}
    assert waiting and any(i in text for i in waiting)                             # the overflow comes next, once


def test_the_command_line_builds_seeds_and_reports(tmp_path, monkeypatch):
    """The relay's entry point (run in the daemon): writes the packet, seeds the fresh window, prints a summary."""
    from hook import Config
    from hook.fixture import make_repo
    root, mp = make_repo(tmp_path, monkeypatch)
    st = write_jsonl(tmp_path / "store.jsonl", rows())
    (tmp_path / "state.json").write_text(json.dumps(STATE))
    (tmp_path / "note.md").write_text(NOTE)
    cfgp = tmp_path / "config.json"
    cfgp.write_text(json.dumps({"root": root, "map": mp, "store": st, "log_dir": str(tmp_path / "log"),
                                "state": str(tmp_path / "state.json")}))
    out = tmp_path / "packet.md"
    summary = packet.main(["--config", str(cfgp), "--note", str(tmp_path / "note.md"), "--sid", "fresh-2",
                           "--out", str(out)])
    assert out.read_text() == summary["text"] and summary["ids"][0] == "r-all" and summary["note"] == "ok"
    assert (tmp_path / "log" / "fresh-2.handover").exists()
    assert packet.main(["--config", str(cfgp), "--note", str(tmp_path / "missing.md"), "--sid", "fresh-3",
                        "--out", str(out)])["note"] == "no note"
