"""The hash lock under image/ (spec M14): 18 wheels, each with a sha256, no MAPIE, sizes as approved."""
import re
from pathlib import Path

LOCK = Path(__file__).resolve().parents[2] / "image" / "wheels.lock"
APPROVED_BYTES = 64_233_683  # IMAGE-LIST.md: 64,806,940 less mapie's 573,257 (hand-worked: 64,806,940 - 573,257 = 64,233,683)


def entries():
    out = []
    for line in LOCK.read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        m = re.fullmatch(r"([A-Za-z0-9_.-]+)==([^ ]+) --hash=sha256:([0-9a-f]{64})  # (\S+\.whl) (\d+)", line)
        assert m, f"lock line does not parse: {line!r}"
        out.append(m.groups())
    return out


def test_eighteen_hashed_wheels():
    assert len(entries()) == 18


def test_no_mapie():
    assert not any("mapie" in e[0].lower() or "mapie" in e[3].lower() for e in entries())
    assert "mapie" not in LOCK.read_text().lower().replace("no mapie", "")


def test_hashes_distinct_and_names_unique():
    es = entries()
    assert len({e[2] for e in es}) == 18
    assert len({e[0].lower() for e in es}) == 18


def test_total_bytes_as_approved():
    assert sum(int(e[4]) for e in entries()) == APPROVED_BYTES


def test_every_line_is_pinned_to_one_version():
    for name, ver, *_ in entries():
        assert re.fullmatch(r"\d+(\.\d+)*", ver), (name, ver)
