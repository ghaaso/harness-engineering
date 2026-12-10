"""The gate's interface (piece 2.2a, unit ct-gate-iface): the call and result types, the shared scrub step, the witness
calls (J5: a lens only against) and the fake 2.3b tests against. Hand-made claims only. Run in ctree-counts:1 with
in-image.sh. Each test names the wrong version it catches."""
import dataclasses

import pytest

import maps.core  # noqa: F401  first: it makes filefind.stores importable without numpy
from lookup import Trace
from lookup.scrub import Scrubber
from store.gate_iface import OUTCOMES, Claim, FakeGate, Gate, Verdict, scrub_claim
from store.journal_iface import FakeJournal, canonical

LIVE = "live-secret-0042"
JWT = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0In0.c2lnbmF0dXJlXzEyMw"
SCRUB = Scrubber([LIVE])


def claim(text="beta returns one", **kw):
    kw.setdefault("kind", "finding")
    kw.setdefault("places", ("pkg/b.py",))
    kw.setdefault("job", "job-1")
    kw.setdefault("session", "s1")
    return Claim(claim=text, **kw)


def raw(j):
    return "\n".join(canonical(r) for r in j.records)


# ---- the types

def test_a_verdict_takes_only_its_outcomes():
    assert set(OUTCOMES) == {"filed", "repeat", "contradicts", "refused", "recorded", "ignored"}
    with pytest.raises(ValueError):
        Verdict("settled")
    v = Verdict("refused", reasons=(("names", "pkg/x.py is no file of the map"),), nearest=(("pkg/x.py", ("pkg/a.py",)),))
    assert v.entry is None and v.conflicts == ()


def test_a_claim_carries_what_the_journal_files_and_nothing_else():
    """The claim's fields are Journal.file's keywords (plus nothing): a wrong version that drops one (the writer's
    answer to a contradiction, say) could never be filed."""
    import inspect
    from store.journal_iface import Journal
    want = set(inspect.signature(Journal.file).parameters) - {"self"}
    assert {f.name for f in dataclasses.fields(Claim)} == want


# ---- one scrub step for every field (KS 5.4; the lookup's scrubber)

def test_scrub_claim_reaches_every_text_of_the_claim():
    """Wrong versions: scrubbing the claim and body only; leaving handles, not_when, because, places or the trace."""
    c = Claim(kind="finding", claim=f"the key {LIVE} works", body=f"token {JWT}\nmail a.person@example.com",
              job=f"job-{LIVE}", session="s1", places=(f"pkg/{LIVE}.py",), handles=(("ident", LIVE), ("prose", JWT)),
              trace=(Trace(f"pkg/{LIVE}.py", "h" * 40, f"pkg/{LIVE}.py#function:x"),), not_when=(f"when {LIVE}",),
              place=f"pkg/{LIVE}.py", supersedes=(), differs=(), because=f"was {LIVE}", slug=LIVE)
    s, kinds = scrub_claim(c, SCRUB)
    text = repr(s)
    assert LIVE not in text and JWT not in text and "a.person@example.com" not in text
    assert set(kinds) == {"<secret>", "<jwt>", "<email>"}
    assert s.trace[0].hash == "h" * 40 and s.kind == "finding" and s.body_only is False
    assert scrub_claim(s, SCRUB) == (s, ())          # placeholders are left as they are


def test_a_scrubber_that_fails_is_not_skipped():
    """Fail closed (KS 5.4): a wrong version that catches the error and files the raw text."""
    def broken(_):
        raise RuntimeError("no")
    with pytest.raises(RuntimeError):
        scrub_claim(claim(), broken)


# ---- the fake (for 2.3b's tests): scripted verdicts, else filed as given

def test_the_fake_returns_scripted_verdicts_in_order_and_keeps_each_call():
    j = FakeJournal()
    v1, v2 = Verdict("refused", reasons=(("form", "two lines"),)), Verdict("contradicts", conflicts=())
    g = FakeGate(j, verdicts=(v1, v2))
    assert g.file(claim("a"), maps=("m",)) is v1
    assert g.file(claim("b")) is v2
    assert [c.claim for c, _ in g.calls] == ["a", "b"] and g.calls[0][1] == ("m",)
    assert j.records == []


def test_the_fake_files_an_unscripted_claim_scrubbed_and_unconfirmed():
    j = FakeJournal()
    g = FakeGate(j, scrubber=SCRUB)
    v = g.file(claim(f"beta returns one with {LIVE}", body=f"Bearer {LIVE}abcdef"))
    assert v.outcome == "filed" and v.state == "unconfirmed" and j.get(v.entry).state == "unconfirmed"
    assert LIVE not in raw(j) and v.scrubbed == ("<secret>",)


def test_the_fake_records_a_repeat_not_a_new_entry():
    j = FakeJournal()
    g = FakeGate(j)
    first = g.file(claim()).entry
    v = g.file(claim(session="s2"))
    assert (v.outcome, v.entry) == ("repeat", first)
    assert j.count() == 1 and j.marks(first).repeats == 1 and j.get(first).state == "unconfirmed"


def test_the_fake_refuses_a_bad_form_without_writing():
    j = FakeJournal()
    v = FakeGate(j).file(claim("two\nlines"))
    assert v.outcome == "refused" and v.reasons[0][0] == "form" and j.records == []


# ---- the witness calls (D7 point 3; J5: a lens counts only against; S7 as tuned)

def test_a_lens_never_settles_and_counts_only_against():
    """Wrong versions: a lens's agreement written as a witness (by check or use), or written at all; a lens accepted by
    witness(); a lens's disagreement dropped."""
    j = FakeJournal()
    g = FakeGate(j)
    e = g.file(claim()).entry
    n = len(j.records)
    for k in range(3):
        v = g.lens(e, agrees=True, ref=f"lens-{k}")
        assert (v.outcome, v.state) == ("ignored", "unconfirmed")
    assert len(j.records) == n and j.marks(e).witnesses == ()
    v = g.witness(e, "lens", "lens-9")
    assert v.outcome == "refused" and len(j.records) == n
    v = g.lens(e, agrees=False, ref="lens-4", because="beta returns two since the edit")
    assert (v.outcome, v.state) == ("recorded", "contested")
    assert j.marks(e).against == (("lens", "lens-4", "beta returns two since the edit"),)


def test_witnesses_settle_by_kind_and_the_owner_settles_a_ruling():
    """Wrong versions: a check settling a ruling; the owner's word not settling one; a use not counting."""
    j = FakeJournal()
    g = FakeGate(j)
    f = g.file(claim()).entry
    u = g.file(claim("alpha calls beta", places=("pkg/a.py",))).entry
    r = g.file(claim("pkg is frozen", kind="ruling", places=("pkg/",))).entry
    assert g.witness(f, "check", "pytest tests/test_b.py@c1").state == "settled"
    assert g.witness(u, "use", "act 7 then pytest@c2").state == "settled"
    assert g.witness(r, "check", "pytest@c1").state == "unconfirmed"
    assert g.witness(r, "owner", "STATE.md:9").state == "settled"


def test_witness_and_against_text_is_scrubbed_and_bad_records_are_refused():
    j = FakeJournal()
    g = FakeGate(j, scrubber=SCRUB)
    e = g.file(claim()).entry
    assert g.witness(e, "check", f"pytest --key {LIVE}").outcome == "recorded"
    assert g.against(e, "correction", "turn 9", f"the owner said {LIVE} is wrong").state == "contested"
    assert LIVE not in raw(j)
    assert g.witness("ks-none-000000", "check", "x").outcome == "refused"
    assert g.lens("ks-none-000000", agrees=True, ref="x").outcome == "refused"
    assert g.against(e, "lens-ish", "x", "y").outcome == "refused"


def test_the_gate_base_files_nothing_itself():
    with pytest.raises(NotImplementedError):
        Gate(FakeJournal(), SCRUB).file(claim())
