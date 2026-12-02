"""The unit writes the manifest and asserts its count (row check 2; spec M1 "Forms").

Hand-derived count with every path type kept. Before forms (M1's table): A 3 x 44 = 132, B 3 x 13 = 39, C 3 x 2 = 6,
D 3 x 156 x 3 = 1404 (12 one-link and 144 two-link types per start kind), E 3 x 12 = 36, F 2, G 9, H 27, R 5: 1660.
Flags enter once: G's trace flag, H's test, main-language and has-definitions flags: 4. The other 1656 amounts enter
three ways: 4968. A value that may not exist has a flag of its own: A's event-clock columns 3 x 4 x 5 = 60 (no pace),
B's maximum, ratio to the candidate's total and the two ages 3 x 4 = 12, C 6, E 36, F's cosine 1, G's depth and two
cosines 3, H's four ages, size and four return probabilities 9, R's pace, median size and days 3: 130.
4968 + 4 + 130 = 5102. Each dropped path type removes 3 columns x 3 forms = 9.
"""
import json

import numpy as np
import pytest

from filefind.graph.columns import ColumnError, column_spec, forms, kept_path_types, raw_columns, write_manifest
from filefind.graph.columns.table import Col


def test_the_manifest_written_holds_5102_columns(tmp_path, fx):
    n = write_manifest(tmp_path / "manifest.json", column_spec())
    back = json.loads((tmp_path / "manifest.json").read_text(encoding="utf-8"))
    assert n == back["count"] == len(back["columns"]) == 5102
    assert len({e["name"] for e in back["columns"]}) == 5102
    by_form = {f: sum(1 for e in back["columns"] if e["form"] == f) for f in ("log", "pct", "rel", "flag", "missing")}
    assert by_form == {"log": 1656, "pct": 1656, "rel": 1656, "flag": 4, "missing": 130}
    assert all(e["name"].startswith(e["block"] + ".") for e in back["columns"])
    raw = raw_columns(fx["q1"][0])
    assert forms(raw, column_spec()).shape == (6, 5102)


def test_dropped_path_types_leave_nine_columns_each(tmp_path, fx):
    raws = [raw_columns(fx[q][0]) for q in ("q1", "q2")]
    kept = kept_path_types(raws)
    assert 0 < len(kept) < 468
    n = write_manifest(tmp_path / "m.json", column_spec(kept))
    assert n == 5102 - 9 * (468 - len(kept))
    x = forms(raws[0], column_spec(kept))
    assert x.shape == (6, n)
    for k, t in kept:          # a kept type is non-zero on some training row
        assert any(np.any(r.cols[f"D.{k}.{t}.count"] != 0) for r in raws)


def test_a_manifest_that_does_not_hold_its_count_is_refused(tmp_path):
    spec = column_spec()
    with pytest.raises(ColumnError):
        write_manifest(tmp_path / "dup.json", spec + (Col("A.change.one.none", "A", "amount", False),))
