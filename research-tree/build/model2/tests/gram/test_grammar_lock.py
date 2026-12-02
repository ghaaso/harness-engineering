"""The grammar lock under grammars/ (spec M14, mb-GRAM): the archive and the manifest are locked by sha256 and size,
the archive's entry equals the release manifest's entry, and what the image unpacked matches. Runs in d2-embed-gpu:5, network off.
The archive and parsers.json live outside the repository (beside the wheels), so what is compared here is the lock, the
manifest copy the image keeps, and the unpacked parsers."""
import hashlib
import json
import os
import re
from pathlib import Path

import tree_sitter_language_pack as tslp

LOCK = Path(__file__).resolve().parents[2] / "grammars" / "grammars.lock"
ARCHIVE = "parsers-linux-x86_64.tar.zst"
# Approved by the owner: archive 23,733,146 bytes, manifest 29,981 bytes (the brief of mb-GRAM, journal r58-0073).
APPROVED = {ARCHIVE: 23_733_146, "parsers.json": 29_981}
# Hand-worked from the archive's member list read in the image: 372 members, one of them the directory '.', so 371 parser
# files; their sizes sum to 532,090,912 bytes. 371 equals the manifest's language count.
UNPACKED_FILES, UNPACKED_BYTES = 371, 532_090_912


def lock():
    out = {}
    for line in LOCK.read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        m = re.fullmatch(r"(\S+) ([0-9a-f]{64}) (\d+)", line)
        assert m, f"lock line does not parse: {line!r}"
        out[m.group(1)] = (m.group(2), int(m.group(3)))
    return out


def libs_dir():
    return Path(tslp.cache_dir())


def manifest():
    return json.loads((libs_dir().parent / "manifest.json").read_bytes())


def test_lock_has_exactly_the_two_files_with_approved_sizes():
    l = lock()
    assert set(l) == set(APPROVED)
    assert {k: v[1] for k, v in l.items()} == APPROVED


def test_archive_entry_of_manifest_equals_lock():
    p = manifest()["platforms"]["linux-x86_64"]
    sha, size = lock()[ARCHIVE]
    assert (p["sha256"], p["size"]) == (sha, size)
    assert p["url"].endswith("/v1.28.0/" + ARCHIVE)


def test_manifest_copy_in_image_hashes_to_the_lock():
    raw = (libs_dir().parent / "manifest.json").read_bytes()
    sha, size = lock()["parsers.json"]
    assert len(raw) == size
    assert hashlib.sha256(raw).hexdigest() == sha


def test_manifest_is_the_release_and_lists_371_languages():
    m = manifest()
    assert m["version"] == "1.28.0"
    assert len(m["languages"]) == 371


def test_unpacked_parsers_count_and_bytes():
    fs = [f for f in os.listdir(libs_dir())]
    assert len(fs) == UNPACKED_FILES
    assert sum(os.path.getsize(libs_dir() / f) for f in fs) == UNPACKED_BYTES


def test_every_lock_line_is_pinned_to_a_sha256_of_64_hex():
    for sha, _ in lock().values():
        assert re.fullmatch(r"[0-9a-f]{64}", sha)
