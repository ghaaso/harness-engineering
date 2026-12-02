"""The SMOKE line (spec M15 point 6; plan row C56; INVENTORY C56: "a SMOKE line to compare with the pod's").

M15 point 6: "A SMOKE line prints the versions, the card, the job, the steps, the loss at fixed steps, the examples seen,
the checkpoint's hash, whether the resumed run equals the unbroken one, and the scorer's output on the fixture."
One line, `SMOKE ` and a JSON object whose keys come in this order and are all required; a missing, extra, null or
non-finite value raises (no silent fallback). The same line is printed on the PC and, after the pod's set-up, on the pod;
`compare_lines` names every difference (pod/pins.py: "a SMOKE line that differs from the PC's in any version refutes
M14").

Assumptions (the specification does not fix them; listed in NOTES.md, "Handed back"):
- "fixed steps" are `LOSS_STEPS`; a run shorter than one of them leaves it out (the keys must be exactly the fixed steps
  the run reached).
- "the checkpoint's hash" is the sha256 of the bytes of the file `model.pt` of the final checkpoint (runtime jobs) or of
  `model.safetensors` (trainer jobs), hex.
- "the scorer's output on the fixture" is a JSON object the caller gives (the measure, the question count, the tier
  cells); only its being present, finite and a mapping is checked here.
"""
from __future__ import annotations

import hashlib
import json
import math
import platform
from pathlib import Path

PREFIX = "SMOKE "
LOSS_STEPS = (1, 10, 50, 100, 200, 300)
FIELDS = ("versions", "card", "job", "steps", "loss_at", "examples_seen", "checkpoint_hash", "resumed_equals_unbroken",
          "scorer")
VERSION_KEYS = ("python", "torch", "cuda", "transformers", "sentence-transformers", "numpy", "torch-geometric",
                "pins_sha256")


class SmokeLineError(ValueError):
    pass


def _finite(v, where):
    if isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v):
        raise SmokeLineError(f"{where}: must be a finite number, got {v!r}")


def _check_json(v, where):
    """Every number anywhere in the value is finite, no null (a gap is not a value), only JSON types."""
    if isinstance(v, dict):
        for k, x in v.items():
            if not isinstance(k, str):
                raise SmokeLineError(f"{where}: key {k!r} is not a string")
            _check_json(x, f"{where}.{k}")
    elif isinstance(v, (list, tuple)):
        for i, x in enumerate(v):
            _check_json(x, f"{where}[{i}]")
    elif v is None:
        raise SmokeLineError(f"{where}: null (a gap is not a value; write the reason as text)")
    elif isinstance(v, bool):
        pass
    elif isinstance(v, (int, float)):
        _finite(v, where)
    elif not isinstance(v, str):
        raise SmokeLineError(f"{where}: {type(v).__name__} is not JSON")


def check_record(rec: dict) -> dict:
    if not isinstance(rec, dict):
        raise SmokeLineError("a SMOKE record is a mapping")
    missing = [f for f in FIELDS if f not in rec]
    extra = sorted(set(rec) - set(FIELDS))
    if missing or extra:
        raise SmokeLineError(f"fields missing {missing}, not in the line {extra}")
    v = rec["versions"]
    if (not isinstance(v, dict) or sorted(v) != sorted(VERSION_KEYS)
            or not all(isinstance(x, str) and x for x in v.values())):
        raise SmokeLineError(f"versions must hold exactly {VERSION_KEYS} as non-empty text, got {v!r}")
    for f in ("card", "job", "checkpoint_hash"):
        if not isinstance(rec[f], str) or not rec[f]:
            raise SmokeLineError(f"{f}: must be non-empty text, got {rec[f]!r}")
    h = rec["checkpoint_hash"]
    if len(h) != 64 or any(c not in "0123456789abcdef" for c in h):
        raise SmokeLineError("checkpoint_hash: must be 64 lower-case hex characters (sha256)")
    for f in ("steps", "examples_seen"):
        if isinstance(rec[f], bool) or not isinstance(rec[f], int) or rec[f] < 1:
            raise SmokeLineError(f"{f}: must be a whole number >= 1, got {rec[f]!r}")
    if not isinstance(rec["resumed_equals_unbroken"], bool):
        raise SmokeLineError("resumed_equals_unbroken: must be true or false")
    la = rec["loss_at"]
    want = [s for s in LOSS_STEPS if s <= rec["steps"]]
    if not isinstance(la, dict) or sorted(int(s) for s in la) != want:
        raise SmokeLineError(f"loss_at must hold exactly the fixed steps reached {want}, got "
                             f"{sorted(la) if isinstance(la, dict) else la!r}")
    for s, x in la.items():
        _finite(x, f"loss_at[{s}]")
    if not isinstance(rec["scorer"], dict) or not rec["scorer"]:
        raise SmokeLineError("scorer: the scorer's output on the fixture must be a non-empty mapping")
    _check_json(rec["scorer"], "scorer")
    return rec


def format_line(rec: dict) -> str:
    check_record(rec)
    out = dict(rec)
    out["loss_at"] = {str(int(s)): rec["loss_at"][s] for s in sorted(rec["loss_at"], key=int)}
    return PREFIX + json.dumps({f: out[f] for f in FIELDS}, separators=(",", ":"), allow_nan=False)


def parse_line(text: str) -> dict:
    text = text.strip()
    if "\n" in text:
        raise SmokeLineError("a SMOKE line is one line")
    if not text.startswith(PREFIX):
        raise SmokeLineError(f"a SMOKE line starts with {PREFIX!r}")
    rec = json.loads(text[len(PREFIX):])
    if list(rec) != list(FIELDS):
        raise SmokeLineError(f"the fields are {list(rec)}, not {list(FIELDS)} in that order")
    rec["loss_at"] = {int(s): x for s, x in rec["loss_at"].items()}
    return check_record(rec)


def compare_lines(a: dict, b: dict) -> list:
    """Every difference between two records, as text: each version separately (a version that differs refutes M14),
    then every other field. Equal records give []."""
    out = []
    for k in VERSION_KEYS:
        if a["versions"][k] != b["versions"][k]:
            out.append(f"version {k}: {a['versions'][k]} / {b['versions'][k]}")
    for f in FIELDS[1:]:
        if a[f] != b[f]:
            out.append(f"{f}: {a[f]} / {b[f]}")
    return out


def file_sha256(path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def checkpoint_hash(out_dir) -> str:
    """The hash of the final checkpoint of a job's output folder (runtime jobs: checkpoints/LATEST names it; trainer
    jobs: the highest checkpoint-N)."""
    out = Path(out_dir)
    latest = out / "checkpoints" / "LATEST"
    if latest.is_file():
        return file_sha256(out / "checkpoints" / latest.read_text().strip() / "model.pt")
    cks = sorted((p for p in out.glob("checkpoint-*") if p.is_dir()), key=lambda p: int(p.name.split("-")[1]))
    if not cks:
        raise SmokeLineError(f"{out}: no checkpoint (checkpoints/LATEST or checkpoint-N)")
    for name in ("model.safetensors", "pytorch_model.bin"):
        if (cks[-1] / name).is_file():
            return file_sha256(cks[-1] / name)
    raise SmokeLineError(f"{cks[-1]}: no model.safetensors")


def versions() -> dict:
    """The versions the line prints, read from the running Python (torch.version.cuda is the build's CUDA)."""
    import importlib.metadata as md

    import torch

    have = sorted(f"{d.metadata['Name'].lower()}=={d.version}" for d in md.distributions())
    return {"python": platform.python_version(), "torch": torch.__version__, "cuda": str(torch.version.cuda),
            "transformers": md.version("transformers"), "sentence-transformers": md.version("sentence-transformers"),
            "numpy": md.version("numpy"), "torch-geometric": md.version("torch-geometric"),
            "pins_sha256": hashlib.sha256("\n".join(have).encode()).hexdigest()}


def card_name() -> str:
    import torch
    if torch.cuda.is_available():
        p = torch.cuda.get_device_properties(0)
        return f"{p.name} {p.total_memory // (1 << 20)} MiB"
    return "none (processor)"
