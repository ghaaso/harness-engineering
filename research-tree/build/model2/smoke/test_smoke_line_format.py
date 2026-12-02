"""The SMOKE line's format (row mb-SMOKE; plan row C56; spec M15 point 6): the line prints the versions, the card, the
job, the steps, the loss at fixed steps, the examples seen, the checkpoint's hash, whether the resumed run equals the
unbroken one, and the scorer's output on the fixture; every field is required; a line read back is the line written; two
lines (PC and pod) are compared field by field.

The breaks these catch: a field dropped or null written as if it were a value, a non-finite loss printed, the loss
at steps the run never reached, a hash that is not the checkpoint file's sha256, a "resumed equals unbroken" printed as
text or a number, a pod whose version differs reported as equal.
"""
import hashlib
import json

import pytest

from smoke import line as L

ABC = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"   # sha256 of the three bytes "abc" (FIPS 180-2)


def versions(**over):
    v = {"python": "3.11.2", "torch": "T", "cuda": "C", "transformers": "X", "sentence-transformers": "S",
         "numpy": "N", "torch-geometric": "G", "pins_sha256": "P"}
    v.update(over)
    return v


def record(**over):
    r = {"versions": versions(), "card": "RTX 12 GB", "job": "toy", "steps": 10, "loss_at": {1: 2.5, 10: 0.5},
         "examples_seen": 80, "checkpoint_hash": ABC, "resumed_equals_unbroken": True,
         "scorer": {"measure": 0.5, "questions": 8}}
    r.update(over)
    return r


def test_the_line_is_written_as_worked_by_hand():
    # steps 10: the fixed steps reached are 1 and 10 (LOSS_STEPS = 1, 10, 50, 100, 200, 300), keys as text sorted by
    # number; every field in the order of M15 point 6; no spaces; one line.
    want = ('SMOKE {"versions":{"python":"3.11.2","torch":"T","cuda":"C","transformers":"X","sentence-transformers":'
            '"S","numpy":"N","torch-geometric":"G","pins_sha256":"P"},"card":"RTX 12 GB","job":"toy","steps":10,'
            '"loss_at":{"1":2.5,"10":0.5},"examples_seen":80,"checkpoint_hash":"' + ABC + '",'
            '"resumed_equals_unbroken":true,"scorer":{"measure":0.5,"questions":8}}')
    got = L.format_line(record())
    assert got == want
    assert "\n" not in got


def test_a_line_read_back_is_the_line_written():
    r = record(loss_at={10: 0.5, 1: 2.5})            # given out of order
    back = L.parse_line(L.format_line(r))
    assert back == record()
    assert list(back) == list(L.FIELDS)
    assert L.format_line(back) == L.format_line(r)


@pytest.mark.parametrize("field", L.FIELDS)
def test_every_field_is_required(field):
    r = record()
    del r[field]
    with pytest.raises(L.SmokeLineError, match=field):
        L.format_line(r)


def test_an_extra_field_raises():
    with pytest.raises(L.SmokeLineError, match="extra_field"):
        L.format_line(record(extra_field=1))


@pytest.mark.parametrize("bad", [
    {"loss_at": {1: float("nan"), 10: 0.5}},                # a non-finite loss
    {"loss_at": {1: float("inf"), 10: 0.5}},
    {"loss_at": {1: 2.5}},                                  # step 10 was reached and has no loss
    {"loss_at": {1: 2.5, 10: 0.5, 50: 0.4}},                # step 50 was never reached (steps 10)
    {"loss_at": {1: 2.5, 10: None}},
    {"resumed_equals_unbroken": 1},                         # a number is not a verdict
    {"resumed_equals_unbroken": "true"},
    {"checkpoint_hash": ABC[:-1]},                          # not a sha256
    {"checkpoint_hash": ABC.upper()},
    {"steps": 0},
    {"examples_seen": 0},
    {"steps": True},
    {"scorer": {}},                                         # nothing to show for the scorer
    {"scorer": {"measure": None}},                          # a gap is not a value
    {"scorer": {"measure": float("nan")}},
    {"card": ""},
    {"versions": versions(torch="")},
])
def test_a_wrong_value_raises(bad):
    with pytest.raises(L.SmokeLineError):
        L.format_line(record(**bad))


def test_a_version_key_missing_raises():
    v = versions()
    del v["cuda"]
    with pytest.raises(L.SmokeLineError, match="versions"):
        L.format_line(record(versions=v))


def test_a_line_that_is_not_one_line_or_has_other_field_order_raises():
    good = L.format_line(record())
    with pytest.raises(L.SmokeLineError):
        L.parse_line(good + "\n" + good)
    with pytest.raises(L.SmokeLineError):
        L.parse_line(good[len("SMOKE "):])
    body = json.loads(good[len("SMOKE "):])
    swapped = {k: body[k] for k in ("card", "versions", *L.FIELDS[2:])}
    with pytest.raises(L.SmokeLineError, match="order"):
        L.parse_line("SMOKE " + json.dumps(swapped))


def test_the_fixed_steps_a_longer_run_must_print():
    # 300 steps reached: all six fixed steps, and no other.
    r = record(steps=300, loss_at={s: 1.0 / s for s in L.LOSS_STEPS})
    assert sorted(L.parse_line(L.format_line(r))["loss_at"]) == [1, 10, 50, 100, 200, 300]
    with pytest.raises(L.SmokeLineError):
        L.format_line(record(steps=300, loss_at={1: 1.0, 10: 0.1}))


def test_the_checkpoint_hash_is_the_sha256_of_the_checkpoint_file(tmp_path):
    # A runtime job: checkpoints/LATEST names the folder holding model.pt. A file of the bytes "abc" hashes to ABC.
    d = tmp_path / "job" / "checkpoints" / "step-000000010"
    d.mkdir(parents=True)
    (d / "model.pt").write_bytes(b"abc")
    (tmp_path / "job" / "checkpoints" / "LATEST").write_text("step-000000010")
    assert L.checkpoint_hash(tmp_path / "job") == ABC
    # A trainer job: the highest checkpoint-N (by number: 9 < 10), its model.safetensors.
    t = tmp_path / "tr"
    for n, data in ((9, b"old"), (10, b"abc")):
        (t / f"checkpoint-{n}").mkdir(parents=True)
        (t / f"checkpoint-{n}" / "model.safetensors").write_bytes(data)
    assert L.checkpoint_hash(t) == ABC
    assert hashlib.sha256(b"old").hexdigest() != ABC
    with pytest.raises(L.SmokeLineError, match="no checkpoint"):
        L.checkpoint_hash(tmp_path / "empty")


def test_two_lines_are_compared_field_by_field():
    a, b = record(), record()
    assert L.compare_lines(a, b) == []
    # a pod whose torch differs and whose loss at step 10 differs: both named, the versions first
    b = record(versions=versions(torch="T2"), loss_at={1: 2.5, 10: 0.6})
    assert L.compare_lines(a, b) == ["version torch: T / T2", "loss_at: {1: 2.5, 10: 0.5} / {1: 2.5, 10: 0.6}"]
    # a pod that did not resume equal
    assert L.compare_lines(a, record(resumed_equals_unbroken=False)) == ["resumed_equals_unbroken: True / False"]


def test_the_line_of_the_running_image_is_complete_and_equal_to_itself():
    # The real versions and card of the running Python (the processor in a landing test).
    v = L.versions()
    assert sorted(v) == sorted(L.VERSION_KEYS) and all(v.values())
    assert len(v["pins_sha256"]) == 64
    r = record(versions=v, card=L.card_name())
    back = L.parse_line(L.format_line(r))
    assert L.compare_lines(back, r) == []
    assert back["card"] in (r["card"],) and ("none" in back["card"] or "MiB" in back["card"])
