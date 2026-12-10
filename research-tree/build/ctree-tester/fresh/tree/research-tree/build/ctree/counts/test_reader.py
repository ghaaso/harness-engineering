"""Hand-made fixtures only; no real transcript text anywhere."""
import json
from collections import Counter

from counts.counts import Tally
from counts.reader import command_paths, command_words, command_mutates, error_template, read_transcript

CWD = "/r"


def asst(mid, t, usage, blocks, cwd=CWD):
    i, cc, cr, out = usage
    return {"type": "assistant", "timestamp": t, "cwd": cwd, "sessionId": "S", "message": {
        "id": mid, "model": "m", "content": blocks,
        "usage": {"input_tokens": i, "cache_creation_input_tokens": cc, "cache_read_input_tokens": cr,
                  "output_tokens": out}}}


def tool(id_, name, **inp):
    return {"type": "tool_use", "id": id_, "name": name, "input": inp}


def res(id_, text, err=None):
    b = {"type": "tool_result", "tool_use_id": id_, "content": text}
    if err is not None:
        b["is_error"] = err
    return {"type": "user", "message": {"content": [b]}}


def write(path, recs, junk=()):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join([json.dumps(r) for r in recs] + list(junk)) + "\n")


def session(tmp_path):
    r1 = "x" * 800
    r2 = "Exit code 1\nNo such file '/r/x'"
    recs = [
        {"type": "attachment", "attachment": {"type": "skill_listing", "names": ["s1", "s2"], "skillCount": 2, "content": "y" * 80}},
        {"type": "user", "message": {"content": "b" * 400}},
        asst("m1", "2026-01-01T00:00:00Z", (2, 1000, 0, 50), [{"type": "text", "text": "t" * 40}]),
        asst("m1", "2026-01-01T00:00:00Z", (2, 1000, 0, 50), [tool("t1", "Read", file_path="/r/a.py", offset=3, limit=9)]),
        res("t1", r1),
        asst("m2", "2026-01-01T00:00:10Z", (2, 100, 1000, 20), [tool("t2", "Bash", command="grep -n foo a.py && ls")]),
        res("t2", r2, True),
        asst("m3", "2026-01-01T00:00:20Z", (2, 100, 1100, 20), [tool("t3", "Edit", file_path="/r/b.py", old_string="a", new_string="b"), tool("t5", "Skill", skill="s1")]),
        res("t3", "ok" * 20, False),
        asst("m4", "2026-01-01T02:00:20Z", (2, 100, 1200, 20), [tool("t4", "Read", file_path="/r/c.py")]),
        res("t4", "z" * 400),
        asst("m5", "2026-01-01T02:00:30Z", (2, 0, 1300, 20), [{"type": "text", "text": "done"}]),
    ]
    p = tmp_path / "proj" / "S.jsonl"
    write(p, recs, junk=["{not json"])
    return p


def test_reader_record(tmp_path):
    fail = Counter()
    meta, calls = read_transcript(session(tmp_path), "proj/S.jsonl", fail)
    assert fail == {"json": 1}
    assert [c["n"] for c in calls] == [1, 2, 3, 4, 5]  # m1's two records are one call
    assert calls[0]["window"] == 1002 and calls[0]["tokens"] == 1052  # input + cache write + cache read + output, once
    assert sum(c["tokens"] for c in calls) == 1052 + 1122 + 1222 + 1322 + 1322
    a = calls[0]["acts"][0]
    assert (a["tool"], a["path"], a["range"], a["ok"], a["result_tok"]) == ("Read", "/r/a.py", [3, 9], True, 200)
    b = calls[1]["acts"][0]
    assert b["cmd_words"] == ["grep", "ls"] and b["keys"] == ["/r/a.py"] and b["ok"] is False
    assert b["err"] == "No such file <S>"
    assert calls[1]["gap"] == 10 and calls[3]["gap"] == 7200 and calls[0]["gap"] is None
    assert [c["mut"] for c in calls] == [False, False, True, False, False]
    assert calls[2]["errs"] == 0 and calls[1]["errs"] == 1
    assert meta["kind"] == "main" and meta["job"] == "proj/S" and meta["packet_tok"] == 100
    assert ["skill", "s1", 10] in meta["catalog"] and meta["uses"]["skill:s1"] == 1


def test_composition_and_working_set(tmp_path):
    _, calls = read_transcript(session(tmp_path), "proj/S.jsonl", Counter())
    t2 = len("Exit code 1\nNo such file '/r/x'") // 4  # item made by call 2 (7 tokens)
    c = [x["comp"] for x in calls]
    assert c[0] == {"catalog": 902, "packet": 100, "again": 0, "dead": 0, "own": 0, "other": 0}
    # call 2: the Bash act names /r/a.py again, so the Read result is 'referred to again'; own = call 1's output tokens
    assert calls[1]["acts"][0]["ws"] == 200 and calls[1]["ws"] == 200
    assert c[1]["again"] == 200 and c[1]["dead"] == 0 and c[1]["own"] == 50  # call 1's output tokens
    # call 3 onward: nothing names a.py again, so both earlier items are dead; the Edit has no earlier item to rely on
    assert c[2]["again"] == 0 and c[2]["dead"] == 200 + t2 and calls[2]["ws"] == 0
    assert c[4]["dead"] == 200 + t2 + 10 + 100  # also the Edit result (10) and c.py (100)
    for x in calls:
        assert sum(x["comp"].values()) == x["window"]  # 'other' is the remainder


def test_command_words_and_paths():
    cmd = "cd /r && FOO=1 git commit -m 'a b; c' | tee out.txt\npython3 - <<'E'\nrm -rf /x\nE\nls ./d >/dev/null 2>&1"
    assert command_words(cmd) == ["git commit", "tee", "python3", "ls"]
    assert command_mutates(cmd) and not command_mutates("ls -la && cat a.py")
    assert command_paths("cat a/b.py /etc/x --out=../c.txt http://h/p.js word", "/r") == ["/r/a/b.py", "/etc/x", "/c.txt"]


def test_error_template():
    assert error_template("Exit code 2\nfatal: bad 'ref' at /a/b line 12 abcdef1234") == "fatal: bad <S> at <P> line <N> <H>"
    assert error_template("") == ""


def test_counts(tmp_path):
    fail = Counter()
    tally = Tally()
    # job p/J: a main session of 5 calls and one helper of 2 calls
    meta, calls = read_transcript(session(tmp_path), "p/J.jsonl", fail)
    tally.add(meta, calls)
    hp = tmp_path / "p" / "J" / "subagents" / "agent-1.jsonl"
    write(hp, [asst("h1", "2026-01-01T00:00:00Z", (5, 0, 500, 5), [tool("a", "Skill", skill="s1")]),
               asst("h2", "2026-01-01T00:10:00Z", (5, 0, 600, 5), [tool("b", "Write", file_path="/r/n.py", content="c")])])
    hm, hc = read_transcript(hp, "p/J/subagents/agent-1.jsonl", fail)
    assert hm["helper"] and hm["job"] == "p/J" and hm["kind"] == "helper"
    tally.add(hm, hc)
    r = tally.result()
    assert r["files"] == 2 and r["calls"] == 7
    assert r["d11_share"]["short_worker_le_30_calls"]["share_of_calls_by_others"] == 5 / 7
    m = r["count7_first_design"]["main"]
    assert m["start_window"]["median"] == 1002 and m["calls_to_first_state_change"]["median"] == 3
    assert m["price_of_start_tokens"]["median"] == 1052 + 1122 + 1222
    assert m["lapses_per_waiting_session"] == 1 and m["first_call_cache_read_share"]["median"] == 0
    h = r["count7_first_design"]["helper"]
    assert h["first_call_cache_read_share"]["median"] == 500 / 505 and h["lapses_per_call"] == 0.5  # 600 s gap > 300 s
    assert r["count7_mistakes_per_100_calls"]["first_calls"] == 100 * 1 / 7
    assert r["count2_working_set"]["Read"]["acts"] == 2
    s1 = [x for x in r["catalog_p"] if x["item"] == "s1" and x["group"] == "main"][0]
    assert s1["p_session"] == 1 and s1["p_call"] == 1 / 5
    assert r["count1_composition"]["all"]["calls"] == 7 and r["count1_composition"]["under50"]["calls"] == 7


def _win(mid, t, w, blocks):
    return asst(mid, t, (0, 0, w, 1), blocks)


def test_b1a_item_before_compaction_is_dead(tmp_path):
    recs = [_win("m1", "2026-01-01T00:00:00Z", 1000, [tool("t1", "Read", file_path="/r/a.py")]), res("t1", "x" * 400),
            _win("m2", "2026-01-01T00:00:01Z", 1100, [{"type": "text", "text": "a"}]),
            _win("m3", "2026-01-01T00:00:02Z", 1200, [{"type": "text", "text": "a"}]),
            _win("m4", "2026-01-01T00:00:03Z", 1300, [{"type": "text", "text": "a"}]),
            _win("m5", "2026-01-01T00:00:04Z", 200, [{"type": "text", "text": "a"}]),  # compaction
            _win("m6", "2026-01-01T00:00:05Z", 300, [tool("t6", "Read", file_path="/r/a.py")]), res("t6", "y" * 40)]
    p = tmp_path / "proj" / "S.jsonl"
    write(p, recs)
    _, calls = read_transcript(p, "proj/S.jsonl", Counter())
    assert [x["comp"]["dead"] for x in calls[:4]] == [0, 100, 100, 100]  # dead from the call after, to the epoch's end
    assert [x["comp"]["again"] for x in calls[:4]] == [0, 0, 0, 0]
    assert calls[5]["ws"] == 0  # the read after the compaction finds nothing of the old item


def test_b1b_cd_folder_is_not_a_reference(tmp_path):
    assert command_paths("cd /r/pkg && make", CWD) == []
    assert command_paths("cat /r/Makefile /r/bin/run", CWD) == ["/r/Makefile", "/r/bin/run"]  # extensionless files stay
    recs = [_win("m1", "2026-01-01T00:00:00Z", 1000, [tool("t1", "Grep", pattern="x", path="/r/pkg"), tool("t2", "Read", file_path="/r/Makefile")]),
            res("t1", "x" * 400), res("t2", "y" * 400),
            _win("m2", "2026-01-01T00:00:01Z", 1100, [tool("t3", "Bash", command="cd /r/pkg && cat /r/Makefile")]), res("t3", "z")]
    p = tmp_path / "proj" / "S.jsonl"
    write(p, recs)
    _, calls = read_transcript(p, "proj/S.jsonl", Counter())
    assert calls[1]["ws"] == 100 and calls[1]["comp"]["again"] == 100  # only the Makefile; the Grep result is dead
    assert calls[1]["comp"]["dead"] == 100
