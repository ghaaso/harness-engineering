"""deliver() over a real lookup() result: 1.1a's hand-made repository and store (test_steps.py's fixture), no real
data. Run in ctree-counts:1 with in-image.sh."""
import json

from lookup.deliver import deliver
from lookup.test_steps import LIVE, SCRUB, E, repo, run  # noqa: F401  (repo is the fixture)


def test_a_lookup_delivers_binding_whole_then_headlines_scrubbed(repo, tmp_path):
    es = [E("rule", kind="ruling", places=("pkg/b.py",), body=f"keep beta pure; token {LIVE}"),
          E("u", places=("pkg/b.py",), state="unconfirmed", claim="beta may be cached"),
          E("nw", places=("pkg/b.py",), not_when=("is set",), claim="beta is pure")]
    res = run(repo, es, kind="place", path="pkg/b.py", text=f"why is beta slow when {LIVE} is set")
    assert [c.id for c in res.binding] == ["rule"] and any(x.startswith("not_when:") for c in res.others
                                                           for x in c.labels)
    log = tmp_path / "outcome.jsonl"
    pk = deliver(res, log=str(log), scrubber=SCRUB, session="s1")
    assert pk.items[0].id == "rule" and pk.items[0].form == "whole" and "keep beta pure" in pk.text
    assert {"u", "nw"} <= {i.id for i in pk.items if i.form == "headline"}
    assert any(i.what == "span" for i in pk.items)
    assert LIVE not in pk.text and LIVE not in log.read_text()
    assert len(pk.text) <= 10000 and json.loads(log.read_text())["offered"][0]["form"] == "whole"
