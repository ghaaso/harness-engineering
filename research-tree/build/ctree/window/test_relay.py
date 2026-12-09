"""The relay and the arms (piece 3a.1, unit ct-relay): a fresh window started by a program at the line, the packet
given exactly once, a stop at the done check or the cap and never a loop; the three arms one config value apart.
Fakes for the sessions; run in ctree-counts:1 with in-image.sh. Each test names the wrong version it catches."""
import itertools

import pytest

from window import arms
from window.line import LINE
from window.relay import relay


class Job:
    """A fake job: window k crosses its line unless k is in `ends`; done after `done_after` windows."""

    def __init__(self, done_after=None, ends=(), first=None):
        self.done_after, self.ends, self.first = done_after, set(ends), first or {}
        self.launched, self.packets, self.ids = [], [], (f"s{i}" for i in itertools.count(1))

    def launch(self, sid, prompt):
        self.launched.append((sid, prompt))
        return {"first_window": self.first.get(len(self.launched))}

    def crossed(self, sid):
        return [s for s, _ in self.launched].index(sid) + 1 not in self.ends

    def packet(self, prev, nxt):
        self.packets.append((prev, nxt))
        return f"PACKET from {prev} for {nxt}"

    def done(self):
        return self.done_after is not None and len(self.launched) >= self.done_after

    def run(self, cap=5, line=None):
        return relay("JOB", self.launch, self.crossed, self.packet, self.done, cap, line=line,
                     new_sid=lambda: next(self.ids))


def test_a_window_at_its_line_is_replaced_by_a_fresh_one_with_the_packet_once():
    """Wrong versions caught: the fresh window resumed (same id) instead of started; the packet built for another
    window than the one it is given to; the packet given twice (as prompt and again later); the job prompt repeated."""
    j = Job(done_after=3)
    out = j.run()
    assert out["stop"] == "done" and [w["n"] for w in out["windows"]] == [1, 2, 3]
    assert j.launched == [("s1", "JOB"), ("s2", "PACKET from s1 for s2"), ("s3", "PACKET from s2 for s3")]
    assert j.packets == [("s1", "s2"), ("s2", "s3")]
    prompts = [p for _, p in j.launched]
    assert len(set(prompts)) == len(prompts) and prompts.count("JOB") == 1
    assert [w["packet"] for w in out["windows"]] == [False, True, True]


def test_the_relay_stops_at_the_done_check_even_when_the_window_crossed():
    """Wrong version caught: a fresh window started after the job is done (crossing tested before done)."""
    j = Job(done_after=1)
    assert j.run()["stop"] == "done" and len(j.launched) == 1 and j.packets == []


def test_the_relay_stops_at_the_cap_and_never_loops():
    """Wrong versions caught: no cap (a job that never passes runs forever); a cap off by one; a packet built for a
    window that is never started."""
    j = Job()
    out = j.run(cap=4)
    assert out["stop"] == "cap" and len(j.launched) == 4 and len(j.packets) == 3


def test_a_window_that_ends_below_its_line_is_not_replaced():
    """Wrong version caught: every ended window replaced (a session that stopped on its own, failed or was capped by
    the runner would be relaunched in a loop)."""
    j = Job(ends={2})
    out = j.run()
    assert out["stop"] == "ended" and len(j.launched) == 2 and not out["windows"][-1]["crossed"]


def test_a_fresh_window_that_begins_past_its_line_stops_the_relay():
    """Wrong version caught: a packet so large that every fresh window starts past the line, relaunched to the cap."""
    j = Job(first={2: 1200})
    out = j.run(cap=9, line=1000)
    assert out["stop"] == "no_room" and len(j.launched) == 2


def test_cap_must_be_positive():
    with pytest.raises(ValueError):
        relay("JOB", None, None, None, None, 0)


# ---- the arms

BASE_ENV = {"PATH": "/usr/bin", "DISABLE_AUTO_COMPACT": "1", "CLAUDE_CODE_AUTO_COMPACT_WINDOW": "200000"}
BASE_SETTINGS = {"permissions": {"allow": ["Read"]},
                 "hooks": {"PreToolUse": [{"matcher": "Read|Bash", "hooks": [{"type": "command", "command": "b"}]}],
                           "UserPromptSubmit": [{"hooks": [{"type": "command", "command": "b"}]}]}}
BASE_HOOK = {"root": "/r", "map": "/m", "store": "/s", "log_dir": "/l"}
RUN = {"note": "/run/job/handover.md", "job": "x"}


def spec(arm):
    return arms.apply(dict(RUN, window=arm), BASE_ENV, BASE_SETTINGS, BASE_HOOK)


def test_the_arms_differ_by_one_config_key():
    """Wrong version caught: arms that need more than the `window` key to tell apart (3a.4 compares them)."""
    runs = [dict(RUN, window=a) for a in arms.ARMS]
    for a, b in itertools.combinations(runs, 2):
        assert {k for k in set(a) | set(b) if a.get(k) != b.get(k)} == {"window"}
    with pytest.raises(ValueError):
        arms.apply(dict(RUN, window="other"), BASE_ENV, BASE_SETTINGS, BASE_HOOK)


def test_stock_is_as_shipped():
    """Wrong version caught: a compaction variable inherited from the caller's environment (stock no longer stock)."""
    s = spec("stock")
    assert s["env"] == {"PATH": "/usr/bin"} and s["settings"] == BASE_SETTINGS and s["hook"] == BASE_HOOK
    assert not s["relay"]


def test_compact_compacts_at_the_line_and_nothing_else_changes():
    """Wrong versions caught: the window set to the line itself (the platform takes 33,000 off: it would compact at
    100,532); a percentage of the model's window; the hook or settings changed."""
    s = spec("compact")
    assert s["env"] == {"PATH": "/usr/bin", "CLAUDE_CODE_AUTO_COMPACT_WINDOW": "166532"}
    assert arms.compact_window(LINE["main"]) - 20_000 - 13_000 == 133_532
    assert s["settings"] == BASE_SETTINGS and s["hook"] == BASE_HOOK and not s["relay"]


def test_line_blocks_compaction_sets_the_line_and_relays():
    """Wrong versions caught: auto compaction only (DISABLE_AUTO_COMPACT leaves /compact); the line without its note;
    the PreToolUse matcher left narrow (Agent, TodoWrite, WebFetch would pass the line); the caller's dicts changed."""
    s = spec("line")
    assert s["env"] == {"PATH": "/usr/bin", "DISABLE_COMPACT": "1"} and s["relay"]
    assert s["hook"] == dict(BASE_HOOK, line={"main": 133_532, "helper": 128_708, "note": RUN["note"]})
    assert [h["matcher"] for h in s["settings"]["hooks"]["PreToolUse"]] == ["*"]
    assert s["settings"]["hooks"]["UserPromptSubmit"] == BASE_SETTINGS["hooks"]["UserPromptSubmit"]
    assert BASE_SETTINGS["hooks"]["PreToolUse"][0]["matcher"] == "Read|Bash"
    low = arms.apply(dict(RUN, window="line", line_main=60_000), BASE_ENV, BASE_SETTINGS, BASE_HOOK)
    assert low["hook"]["line"]["main"] == 60_000
    with pytest.raises(ValueError):
        arms.apply({"window": "line"}, BASE_ENV, BASE_SETTINGS, BASE_HOOK)
