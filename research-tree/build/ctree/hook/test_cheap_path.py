"""The hook on the store's side alone (piece 2.3a): no code channels, no span candidates or headlines, binding whole
and first, one count line, commands resolved against their working directory, the journal kept open. Hand-made
repository; run in ctree-counts:1 with in-image.sh. Each test names the wrong version it catches."""
import dataclasses
import json

import pytest

import maps.core  # noqa: F401
from hook import core, handle
from hook.fixture import NOW, Spy, config, entry, event, log_records, make_repo, t_prompt, write_jsonl
from store.journal import JournalStore

PROMPT = [t_prompt("the bug is in fn_17 of pkg/big.py")]


@pytest.fixture()
def repo(tmp_path, monkeypatch):
    return make_repo(tmp_path, monkeypatch)


def ev(tmp_path, root, name, tool=None, ti=None, **kw):
    return event(name, tool, ti, transcript=write_jsonl(tmp_path / "t.jsonl", PROMPT), root=root, **kw)


def ctx(out):
    return (out or {}).get("hookSpecificOutput", {}).get("additionalContext", "")


def test_no_span_candidate_and_no_code_headline_in_any_delivery(tmp_path, repo):
    """Wrong version caught: the config's default leaves the channels on (the trial's 98 % unused code headlines)."""
    root, mp = repo
    cfg = config(tmp_path, root, mp, [entry("e-big", places=["pkg/big.py"], state="unconfirmed")])
    for e in (ev(tmp_path, root, "UserPromptSubmit", prompt="fix fn_17 in pkg/big.py"),
              ev(tmp_path, root, "PreToolUse", "Bash", {"command": "python -m pytest pkg/big.py fn_17"}),
              ev(tmp_path, root, "PreToolUse", "Read", {"file_path": f"{root}/pkg/big.py"}, tuid="t3")):
        spy = Spy()
        out = handle(e, cfg, deliver=spy, now=NOW)
        assert not any(c.what == "span" for lk, _ in spy.calls for c in lk.binding + lk.others)
        assert "- code " not in ctx(out)
        assert log_records(cfg)[-1]["spans"] == []
    assert cfg.code_channels is False
    on = dataclasses.replace(cfg, code_channels=True, log_dir=str(tmp_path / "log2"))
    spy = Spy()
    handle(ev(tmp_path, root, "UserPromptSubmit", prompt="fix fn_17 in pkg/big.py"), on, deliver=spy, now=NOW)
    assert any(c.what == "span" for lk, _ in spy.calls for c in lk.others)      # the way back is the switch


def test_binding_whole_and_first_then_headlines_then_one_count_line(tmp_path, repo):
    """Wrong version caught: a headline before a binding entry, a cut binding entry, or no count line when entries
    were left out."""
    root, mp = repo
    es = [entry(f"hint-{i:03d}-with-a-long-identifier", state="unconfirmed", places=["pkg/small.py"])
          for i in range(200)]
    es.append(entry("r-whole", kind="ruling", places=["pkg/small.py"], claim="small is small", body="B" * 1500))
    cfg = config(tmp_path, root, mp, es)
    out = handle(ev(tmp_path, root, "PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}), cfg, now=NOW)
    lines = ctx(out).split("\n")
    assert lines[1].startswith("## ruling r-whole") and "B" * 1500 in lines[2]
    assert all(x.startswith("- finding hint-") for x in lines[3:-1]) and len(lines) > 20
    n_left = 200 - (len(lines) - 4)
    assert lines[-1].startswith(f"+ {n_left} more not shown") and sum("more not shown" in x for x in lines) == 1


def test_a_command_in_a_sub_folder_reaches_the_entry_at_the_file_it_names(tmp_path, repo):
    """Wrong version caught: the path read as written, so `cat small.py` run in pkg/ named nothing."""
    root, mp = repo
    cfg = config(tmp_path, root, mp, [entry("r-small", kind="ruling", places=["pkg/small.py"], body="whole")])
    out = handle(event("PreToolUse", "Bash", {"command": "cat small.py"}, cwd=f"{root}/pkg", root=root,
                       transcript=write_jsonl(tmp_path / "t.jsonl", PROMPT)), cfg, now=NOW)
    assert "r-small" in ctx(out) and log_records(cfg)[-1]["entries"] == ["r-small"]


def test_the_journal_is_read_once_then_by_appended_bytes(tmp_path, repo, monkeypatch):
    """Wrong version caught: the store loaded again at every event (the whole journal read and folded each time), or
    kept but blind to a record appended since."""
    root, mp = repo
    j = JournalStore(tmp_path / "home", create=True)
    j.file(kind="finding", claim="small returns one", job="j", session="s", places=("pkg/small.py",))
    cfg = dataclasses.replace(config(tmp_path, root, mp, []), store=str(j.path),
                              store_loader="store.journal:JournalStore.load")
    loads = []
    real = JournalStore.load.__func__
    monkeypatch.setattr(JournalStore, "load", classmethod(lambda c, p: loads.append(p) or real(c, p)))
    core._STORES.clear()
    out = handle(ev(tmp_path, root, "PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}), cfg, now=NOW)
    assert "small returns one" in ctx(out)
    kept = core._store(cfg)
    fold, size = kept._f, kept._off
    j.file(kind="finding", claim="frozen is frozen", job="j", session="s", places=("pkg/frozen.py",))   # appended
    out = handle(ev(tmp_path, root, "PreToolUse", "Read", {"file_path": f"{root}/pkg/frozen.py"}, tuid="t2"), cfg,
                 now=NOW)
    assert "frozen is frozen" in ctx(out)
    assert len(loads) == 1 and core._store(cfg) is kept and kept._f is fold and kept._off > size
