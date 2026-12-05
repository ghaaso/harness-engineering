"""The hook end to end (`hook.handle`) on a hand-made repository, its map, a store file and transcripts, with a stub
of 1.1b's deliver. Each invariant has a test a plausible wrong version fails (named in the test)."""
import dataclasses
import json
import os
import subprocess
import sys

import pytest

from hook import CAP, handle
from hook.fixture import (BIG, NOW, Spy, config, entry, event, fn_lines, log_records, make_repo, t_compact,
                          t_context, t_prompt, t_read_result, t_result, t_tool_use, write_jsonl)


@pytest.fixture()
def repo(tmp_path, monkeypatch):
    return make_repo(tmp_path, monkeypatch)


def run(tmp_path, repo, ev_args, entries=(), checks=None, transcript=(), deliver=None):
    root, mp = repo
    cfg = config(tmp_path, root, mp, list(entries), checks)
    tr = write_jsonl(tmp_path / "t.jsonl", list(transcript))
    d = deliver or Spy()
    name, tool, ti = ev_args
    out = handle(event(name, tool, ti, transcript=tr, root=root), cfg, deliver=d, now=NOW)
    return out, d, cfg


def ctx(out):
    return (out or {}).get("hookSpecificOutput", {}).get("additionalContext", "")


def held_before(cfg, entries=(), spans=(), window=0, session="s1"):
    """A record of an earlier reply in the hook's log (what the window holds of its deliveries)."""
    os.makedirs(cfg.log_dir, exist_ok=True)
    with open(f"{cfg.log_dir}/{session}.jsonl", "a") as f:
        f.write(json.dumps({"window": window, "entries": list(entries), "spans": list(spans)}) + "\n")


# ---- delivery at the first touch of a place, once per window

def test_first_touch_delivers_binding_whole_and_logs_its_ids(tmp_path, repo):
    root, _ = repo
    ents = [entry("e-small", places=["pkg/small.py"], body="the body of e-small")]
    out, d, cfg = run(tmp_path, repo, ("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}), ents)
    assert len(d.calls) == 1 and d.calls[0][1]["budget_chars"] <= CAP - 1000
    text = ctx(out)
    assert "e-small" in text and "the body of e-small" in text and "held:" not in text
    assert "updatedInput" not in out["hookSpecificOutput"]          # small file: never cut
    rec = log_records(cfg)[-1]
    assert rec["delivered"][0] == "e-small" and rec["entries"] == ["e-small"] and rec["window"] == 0


def test_a_place_the_window_holds_gets_nothing_again(tmp_path, repo):
    """Wrong version caught: delivery at every read of a place (the manifest's places ignored)."""
    root, _ = repo
    ents = [entry("e-small", places=["pkg/small.py"])]
    out, d, cfg = run(tmp_path, repo, ("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}), ents,
                      transcript=[t_prompt("go"), t_read_result(f"{root}/pkg/small.py")])
    assert out is None and d.calls == []
    assert log_records(cfg)[-1]["held"] is True


def test_what_the_window_holds_is_handed_to_the_lookup(tmp_path, repo):
    """Wrong version caught: the lookup called with an empty manifest, so an entry delivered at another place is
    delivered again."""
    root, mp = repo
    ents = [entry("e-both", places=["pkg/small.py", "pkg/frozen.py"])]
    held_before(config(tmp_path, root, mp, ents), ["e-both"])
    out, d, _ = run(tmp_path, repo, ("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}), ents,
                    transcript=[t_prompt("go"), t_read_result(f"{root}/pkg/frozen.py")])
    lk = d.calls[0][0]
    assert "e-both" in lk.question.manifest.entries
    assert "e-both" not in [c.id for c in lk.binding + lk.others] and "e-both" not in ctx(out)


def test_prompts_and_errors_go_to_the_lookup_with_their_events_name(tmp_path, repo):
    ents = [entry("e-tmpl", handles=[["tmpl", "x"]], places=["pkg/small.py"])]
    out, d, _ = run(tmp_path, repo, ("UserPromptSubmit", None, None), ents)
    assert d.calls and d.calls[0][0].question.kind == "prompt"
    root, mp = repo
    cfg = config(tmp_path, root, mp, ents)
    st = Spy()
    handle(event("PostToolUseFailure", "Bash", {"command": "make"}, root=root, error="Error: no rule tiny"), cfg,
           deliver=st, now=NOW)
    assert st.calls[0][0].question.kind == "error"


# ---- refusal of a checkable binding

def test_a_write_against_a_checkable_binding_is_refused_with_the_entry(tmp_path, repo):
    """Wrong versions caught: the refusal left to the lookup's delivery (the write goes through); the reason without
    the entry; the refused entry not logged as held."""
    root, _ = repo
    ents = [entry("r-frozen", kind="ruling", places=["pkg/frozen.py"], claim="frozen.py is frozen",
                  body="change it only with the owner's word")]
    checks = [{"id": "r-frozen", "act_check": {"kind": "write_path", "paths": ["pkg/frozen.py"]}}]
    out, d, cfg = run(tmp_path, repo, ("PreToolUse", "Edit", {"file_path": f"{root}/pkg/frozen.py",
                                                              "old_string": "2", "new_string": "3"}), ents, checks)
    h = out["hookSpecificOutput"]
    assert h["permissionDecision"] == "deny"
    assert "r-frozen" in h["permissionDecisionReason"] and "owner's word" in h["permissionDecisionReason"]
    assert log_records(cfg)[-1]["refused"] == "r-frozen" and log_records(cfg)[-1]["entries"] == ["r-frozen"]
    assert d.calls == []
    # the same write elsewhere, and a shell write to it
    out2, _, _ = run(tmp_path, repo, ("PreToolUse", "Edit", {"file_path": f"{root}/pkg/small.py",
                                                             "old_string": "1", "new_string": "3"}), ents, checks)
    assert (out2 or {}).get("hookSpecificOutput", {}).get("permissionDecision") != "deny"
    out3, _, _ = run(tmp_path, repo, ("PreToolUse", "Bash", {"command": "echo x > pkg/frozen.py"}), ents, checks)
    assert out3["hookSpecificOutput"]["permissionDecision"] == "deny"


# ---- the read cut to the place

PROMPT = [t_prompt("the bug is in fn_17 of pkg/big.py")]


def cut_of(out):
    u = out["hookSpecificOutput"].get("updatedInput")
    return None if u is None else (u["offset"], u["offset"] + u["limit"] - 1)


def test_a_whole_read_is_cut_to_the_place_and_never_hides_it(tmp_path, repo):
    """Wrong versions caught: limit off by one (the span's last line hidden); the cut placed by the first name in the
    file instead of the named one; no line saying what was left out."""
    root, _ = repo
    out, _, cfg = run(tmp_path, repo, ("PreToolUse", "Read", {"file_path": f"{root}/pkg/big.py"}), (),
                      transcript=PROMPT)
    a, b = fn_lines(17)
    first, last = cut_of(out)
    assert first <= a and b <= last and last - first + 1 < 30
    assert out["hookSpecificOutput"]["permissionDecision"] == "allow"
    assert out["hookSpecificOutput"]["updatedInput"]["file_path"] == f"{root}/pkg/big.py"
    t = ctx(out)
    assert f"cut to lines {first}-{last} of 250" in t and f"1-{first - 1}" in t and f"{last + 1}-250" in t
    assert "fn_17" in t
    rec = log_records(cfg)[-1]
    assert rec["asked"] == "whole" and rec["given"] == [first, last]


def test_a_search_hit_is_a_place_too(tmp_path, repo):
    root, _ = repo
    tr = [t_prompt("look around"), t_tool_use("Grep", {"pattern": "y = x"}), t_result("pkg/big.py:203:    y = x + 1")]
    out, _, _ = run(tmp_path, repo, ("PreToolUse", "Read", {"file_path": f"{root}/pkg/big.py"}), (), transcript=tr)
    first, last = cut_of(out)
    a, b = fn_lines(40)          # line 203 lies in fn_40 (201-204)
    assert first <= a and b <= last


def test_what_delivered_entries_point_at_is_never_cut(tmp_path, repo):
    """Wrong versions caught: the cut made from the named place alone, hiding a span a delivered entry rests on;
    a whole-file trace ignored."""
    root, mp = repo
    from maps import span_ids
    import sqlite3
    con = sqlite3.connect(mp)
    st = {s for s, _h in span_ids(con).values() if s.startswith("pkg/big.py#") and s.endswith("fn_30")}
    con.close()
    assert st
    span_e = entry("e-span", places=["pkg/big.py"], trace=[{"path": "pkg/big.py", "hash": "h", "span": st.pop()}])
    out, _, _ = run(tmp_path, repo, ("PreToolUse", "Read", {"file_path": f"{root}/pkg/big.py"}), [span_e],
                    transcript=PROMPT)
    if "updatedInput" in out["hookSpecificOutput"]:
        first, last = cut_of(out)
        assert first <= fn_lines(17)[0] and fn_lines(30)[1] <= last
    whole_e = entry("e-whole", places=["pkg/big.py"], trace=[{"path": "pkg/big.py", "hash": "h", "span": None}])
    out2, _, _ = run(tmp_path, repo, ("PreToolUse", "Read", {"file_path": f"{root}/pkg/big.py"}), [whole_e],
                     transcript=PROMPT)
    assert "updatedInput" not in out2["hookSpecificOutput"] and "e-whole" in ctx(out2)


def test_no_cut_when_asked_past_the_gate_or_when_the_map_is_not_the_file(tmp_path, repo):
    root, _ = repo
    out, _, _ = run(tmp_path, repo, ("PreToolUse", "Read", {"file_path": f"{root}/pkg/big.py", "offset": 1,
                                                            "limit": 250}), (), transcript=PROMPT)
    assert out is None or "updatedInput" not in out["hookSpecificOutput"]
    with open(f"{root}/pkg/big.py", "w") as f:
        f.write("# changed\n" + BIG)
    out2, _, _ = run(tmp_path, repo, ("PreToolUse", "Read", {"file_path": f"{root}/pkg/big.py"}), (),
                     transcript=PROMPT)
    assert out2 is None or "updatedInput" not in out2["hookSpecificOutput"]


# ---- the read-event log and the cap

def test_every_read_event_is_logged_whatever_happens(tmp_path, repo):
    """Wrong version caught: the record written only on a delivery (or lost when the lookup fails), so held places,
    searches, reads outside the repository and failures go uncounted."""
    root, mp = repo
    cfg = config(tmp_path, root, mp, [entry("e-small", places=["pkg/small.py"])])
    tr = write_jsonl(tmp_path / "t.jsonl", [t_prompt("go"), t_read_result(f"{root}/pkg/frozen.py")])
    evs = [("Read", {"file_path": f"{root}/pkg/small.py"}, Spy()),
           ("Read", {"file_path": f"{root}/pkg/frozen.py"}, Spy()),          # held
           ("Read", {"file_path": "/etc/hosts"}, Spy()),                      # outside
           ("Grep", {"pattern": "fn_", "path": f"{root}/pkg"}, Spy()),
           ("Glob", {"pattern": "**/*.py"}, Spy()),
           ("Read", {"file_path": f"{root}/pkg/big.py"}, Spy(fail=True))]     # deliver raises
    outs = [handle(event("PreToolUse", t, ti, transcript=tr, root=root, tuid=f"tu{i}"), cfg, deliver=d, now=NOW)
            for i, (t, ti, d) in enumerate(evs)]
    recs = log_records(cfg)
    assert [r["tool_use_id"] for r in recs] == [f"tu{i}" for i in range(len(evs))]
    assert [r["kind"] for r in recs] == ["read", "read", "read", "search", "search", "read"]
    assert recs[1]["held"] is True and recs[2]["path"] is None
    assert recs[5]["error"].startswith("RuntimeError") and outs[5] is None
    assert all("ms" in r for r in recs)


def test_the_added_text_stays_under_the_platform_cap(tmp_path, repo):
    root, _ = repo
    ents = [entry("e-small", places=["pkg/small.py"])]
    out, d, _ = run(tmp_path, repo, ("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}), ents,
                    deliver=Spy(fill=8900))
    assert len(ctx(out)) <= CAP
    out2, _, cfg = run(tmp_path, repo, ("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}), ents,
                       deliver=Spy(fill=CAP + 1))   # deliver over its budget
    assert out2 is None and "over the cap" in log_records(cfg)[-1]["error"]


def test_the_module_reads_stdin_and_fails_open(tmp_path, repo):
    root, mp = repo
    cfg = config(tmp_path, root, mp, [])
    cp = tmp_path / "cfg.json"
    cp.write_text(json.dumps(cfg.__dict__))
    ev = json.dumps(event("PreToolUse", "Glob", {"pattern": "*"}, root=root))
    env = dict(os.environ, CTREE_HOOK_CONFIG=str(cp))
    r = subprocess.run([sys.executable, "-m", "hook"], input=ev, capture_output=True, text=True, env=env)
    assert r.returncode == 0 and r.stdout == "" and len(log_records(cfg)) == 1
    env.pop("CTREE_HOOK_CONFIG")
    r = subprocess.run([sys.executable, "-m", "hook"], input=ev, capture_output=True, text=True, env=env)
    assert r.returncode == 0 and r.stdout == ""


# ---- 1.1b's duties for the hook: overflow, one scrubber, a binding entry longer than the budget

def ruling(i, place, n):
    return entry(i, kind="ruling", places=[place], claim=f"rule {i}", body=f"{i} " + "b" * n)


def test_binding_overflow_comes_first_in_the_next_delivery(tmp_path, repo):
    """Wrong versions caught: Pack.overflow dropped (a binding entry never delivered); the waiting entry put after
    the next act's own binding entries; an entry delivered from the queue not marked as held."""
    root, mp = repo
    ents = [ruling("r1", "pkg/small.py", 4000), ruling("r2", "pkg/small.py", 4000), ruling("r3", "pkg/small.py", 4000),
            ruling("r4", "pkg/frozen.py", 100)]
    cfg = config(tmp_path, root, mp, ents)
    tr = write_jsonl(tmp_path / "t.jsonl", [t_prompt("go")])
    o1 = handle(event("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}, transcript=tr, root=root), cfg,
                now=NOW)
    t1 = ctx(o1)
    assert "r1 b" in t1 and "r2 b" in t1 and "r3 b" not in t1 and len(t1) <= CAP
    assert log_records(cfg)[-1]["overflow_out"] == ["r3"]
    o2 = handle(event("PreToolUse", "Read", {"file_path": f"{root}/pkg/frozen.py"}, transcript=tr, root=root,
                      tuid="tu2"), cfg, now=NOW)
    t2 = ctx(o2)
    assert "r3 b" in t2 and "r4 b" in t2 and t2.index("r3 b") < t2.index("r4 b")
    rec = log_records(cfg)[-1]
    assert rec["entries"][:2] == ["r3", "r4"] and rec["overflow_in"] == ["r3"] and rec["overflow_out"] == []


def test_a_waiting_entry_the_window_already_holds_is_not_sent_again(tmp_path, repo):
    root, mp = repo
    cfg = config(tmp_path, root, mp, [])
    os.makedirs(cfg.log_dir)
    with open(f"{cfg.log_dir}/s1.pending.json", "w") as f:
        json.dump([["r3", "## ruling r3: rule r3"]], f)
    held_before(cfg, ["r3"])
    tr = write_jsonl(tmp_path / "t.jsonl", [t_prompt("go")])
    out = handle(event("UserPromptSubmit", transcript=tr, root=root, prompt="next"), cfg, now=NOW)
    assert "rule r3" not in ctx(out)


def test_a_binding_entry_longer_than_the_budget_goes_alone_and_whole(tmp_path, repo):
    """Choice 6 (NOTES-1.2.md): never split, never refused; alone, whole, over the budget, logged. Wrong versions
    caught: the entry truncated to fit; the entry left waiting for ever; other text sent beside it."""
    root, mp = repo
    ents = [ruling("rbig", "pkg/small.py", 9500), ruling("r4", "pkg/frozen.py", 100)]
    cfg = config(tmp_path, root, mp, ents)
    tr = write_jsonl(tmp_path / "t.jsonl", [t_prompt("go")])
    handle(event("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}, transcript=tr, root=root), cfg, now=NOW)
    assert log_records(cfg)[-1]["overflow_out"] == ["rbig"]
    o2 = handle(event("PreToolUse", "Read", {"file_path": f"{root}/pkg/frozen.py"}, transcript=tr, root=root,
                      tuid="tu2"), cfg, now=NOW)
    t2 = ctx(o2)
    assert "rbig " + "b" * 9500 in t2 and "r4 b" not in t2 and t2.endswith("b" * 9500)
    rec = log_records(cfg)[-1]
    assert rec["over_budget"] == "rbig" and rec["overflow_out"] == ["r4"]   # the act's own binding waits its turn


def test_one_scrubber_for_lookup_and_deliver_knows_the_roots_env_file(tmp_path, repo):
    """Wrong version caught: deliver left to its default scrubber, which reads only the process environment."""
    root, _ = repo
    secret = "dotenv-secret-7781"
    with open(f"{root}/.env", "w") as f:
        f.write(f"API_KEY={secret}\n")
    d = Spy()
    run(tmp_path, repo, ("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}),
        [entry("e-small", places=["pkg/small.py"])], deliver=d)
    sc = d.calls[0][1]["scrubber"]
    assert sc is not None and secret not in sc(f"key {secret}")
    assert d.calls[0][1]["session"] == "s1" and d.calls[0][1]["calls_left"] is None


# ---- fixes after trial run 1 (NOTES-1.2.md, "Fixes after the trial (5 Dec)")

def test_the_added_text_never_exceeds_the_cap_even_with_200_headlines(tmp_path, repo):
    """Trial run 1: a list of the delivered ids came on top of a full delivery, so the added text went over the cap
    and the whole delivery was dropped. Wrong version caught: anything the hook adds outside the budget."""
    root, _ = repo
    ents = [entry(f"entry-with-a-long-identifier-{i:03d}", state="unconfirmed", places=["pkg/small.py"])
            for i in range(200)]
    out, _, cfg = run(tmp_path, repo, ("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}), ents)
    rec = log_records(cfg)[-1]
    text = ctx(out)
    assert rec["error"] is None and 0 < len(text) <= CAP
    assert len(rec["delivered"]) >= 50 and all(i in text for i in rec["delivered"])
    assert "held:" not in text


def test_an_entry_longer_than_the_budget_goes_without_a_cut_or_its_note(tmp_path, repo):
    """The one exception to the cap is a binding entry longer than the budget, alone. Wrong version caught: the read
    cut's note added beside it (over the cap), or the read cut without its note."""
    root, mp = repo
    cfg = config(tmp_path, root, mp, [ruling("rbig", "pkg/small.py", 9900)])
    tr = write_jsonl(tmp_path / "t.jsonl", PROMPT)
    handle(event("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}, transcript=tr, root=root), cfg, now=NOW)
    o2 = handle(event("PreToolUse", "Read", {"file_path": f"{root}/pkg/big.py"}, transcript=tr, root=root,
                      tuid="tu2"), cfg, now=NOW)
    h = o2["hookSpecificOutput"]
    assert "updatedInput" not in h and "cut to lines" not in h["additionalContext"]
    assert h["additionalContext"].startswith("## ruling rbig") and h["additionalContext"].endswith("b" * 9900)
    assert log_records(cfg)[-1]["over_budget"] == "rbig"


def test_ids_are_held_from_the_hooks_own_log_until_a_compaction(tmp_path, repo):
    """D5 point 6 (once per window), read from the hook's log, not from text in the window. Wrong versions caught:
    held ids read from the window's text (the hook writes none, so an entry comes again at the next place); held ids
    kept across a compaction."""
    root, mp = repo
    cfg = config(tmp_path, root, mp, [entry("e-both", places=["pkg/small.py", "pkg/frozen.py"])])
    lines = [t_prompt("go")]
    tr = write_jsonl(tmp_path / "t.jsonl", lines)

    def read(path, tuid):
        return ctx(handle(event("PreToolUse", "Read", {"file_path": f"{root}/{path}"}, transcript=tr, root=root,
                                tuid=tuid), cfg, now=NOW))

    assert "e-both" in read("pkg/small.py", "tu1")
    write_jsonl(tr, lines + [t_read_result(f"{root}/pkg/small.py")])
    assert "e-both" not in read("pkg/frozen.py", "tu2")                   # held: delivered in this window
    write_jsonl(tr, lines + [t_read_result(f"{root}/pkg/small.py"), t_read_result(f"{root}/pkg/frozen.py"),
                             t_compact(), t_prompt("go on")])
    assert "e-both" in read("pkg/small.py", "tu3")                         # a new window holds nothing
    recs = log_records(cfg)
    assert [r["window"] for r in recs] == [0, 0, 1] and recs[0]["entries"] == ["e-both"]


def test_a_delivery_the_platform_timed_out_is_not_held(tmp_path, repo):
    """A reply not ready by the deadline (set below the settings file's timeout, where the platform kills the call)
    is not sent and its ids are not held. Wrong version caught: ids logged as delivered when nothing reached the
    session, so they are never delivered."""
    root, mp = repo
    cfg = config(tmp_path, root, mp, [entry("e-both", places=["pkg/small.py", "pkg/frozen.py"])])
    tr = write_jsonl(tmp_path / "t.jsonl", [t_prompt("go")])
    slow = dataclasses.replace(cfg, deadline_ms=50)
    o1 = handle(event("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}, transcript=tr, root=root), slow,
                deliver=Spy(delay=0.3), now=NOW)
    rec = log_records(cfg)[-1]
    assert o1 is None and rec["late"][0] == "e-both" and rec["delivered"] == [] and rec["entries"] == []
    o2 = handle(event("PreToolUse", "Read", {"file_path": f"{root}/pkg/frozen.py"}, transcript=tr, root=root,
                      tuid="tu2"), cfg, now=NOW)
    assert "e-both" in ctx(o2)


def test_a_refusal_is_held_from_the_log_and_carries_no_id_list(tmp_path, repo):
    root, mp = repo
    ents = [entry("r-frozen", kind="ruling", places=["pkg/frozen.py"], claim="frozen.py is frozen")]
    checks = [{"id": "r-frozen", "act_check": {"kind": "write_path", "paths": ["pkg/frozen.py"]}}]
    cfg = config(tmp_path, root, mp, ents, checks)
    tr = write_jsonl(tmp_path / "t.jsonl", [t_prompt("go")])
    o1 = handle(event("PreToolUse", "Edit", {"file_path": f"{root}/pkg/frozen.py", "old_string": "2",
                                             "new_string": "3"}, transcript=tr, root=root), cfg, now=NOW)
    assert o1["hookSpecificOutput"]["permissionDecision"] == "deny"
    assert "held:" not in o1["hookSpecificOutput"]["permissionDecisionReason"]
    assert log_records(cfg)[-1]["entries"] == ["r-frozen"]
    ask = "what about pkg/frozen.py"
    o2 = handle(event("UserPromptSubmit", transcript=tr, root=root, prompt=ask, tuid="tu2"), cfg, now=NOW)
    assert "r-frozen" not in ctx(o2)
    o3 = handle(event("UserPromptSubmit", transcript=tr, root=root, prompt=ask, session_id="s2"), cfg, now=NOW)
    assert "r-frozen" in ctx(o3)                                           # another session does not hold it
