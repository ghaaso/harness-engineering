"""The carried ranges, stored (spec M8 point 2: "The carried ranges are stored"; point 5: chunks are labelled later from
them with no new pass over the repositories).

Two Parquet files (zstd), written and read back exactly:
- `carried_ranges`: one row per answer row, with its status, both paths, both commits, every hunk as the answer gave it
  and the runs of base lines it carried to, and the flags.
- `label_counts`: one row per question: the counts M8 point 1 reports beside every measure.
"""
from __future__ import annotations

import dataclasses

import pyarrow as pa
import pyarrow.parquet as pq

from .carry import STATUSES, CarriedHunk, FileLabel, LabelError, QuestionCounts

RUN = pa.struct([("start", pa.int64()), ("end", pa.int64())])
HUNK = pa.struct([("old_start", pa.int64()), ("old_len", pa.int64()), ("runs", pa.list_(RUN))])

CARRIED_SCHEMA = pa.schema([
    ("question_id", pa.string()), ("path", pa.string()), ("old_path", pa.string()), ("change", pa.string()),
    ("incidental", pa.string()), ("status", pa.string()), ("label_base", pa.string()), ("base_commit", pa.string()),
    ("label_path", pa.string()), ("base_path", pa.string()), ("hunks", pa.list_(HUNK)),
    ("flags", pa.list_(pa.string())),
])
COUNTS_SCHEMA = pa.schema([
    ("question_id", pa.string()), ("n_right", pa.int64()), ("n_masked", pa.int64()), ("n_added", pa.int64()),
    ("n_created_between", pa.int64()), ("n_fallback", pa.int64()), ("has_pair", pa.bool_()),
    ("rename_limit_hit", pa.bool_()),
])


def _file_record(f: FileLabel) -> dict:
    d = dataclasses.asdict(f)
    d["hunks"] = [{"old_start": h.old_start, "old_len": h.old_len,
                   "runs": [{"start": a, "end": b} for a, b in h.runs]} for h in f.hunks]
    d["flags"] = list(f.flags)
    return d


def _file_from(r: dict) -> FileLabel:
    if r["status"] not in STATUSES:
        raise LabelError(f"carried_ranges: status {r['status']!r} is not one of {STATUSES}")
    hunks = tuple(CarriedHunk(h["old_start"], h["old_len"], tuple((x["start"], x["end"]) for x in h["runs"]))
                  for h in r["hunks"])
    return FileLabel(**{**r, "hunks": hunks, "flags": tuple(r["flags"])})


def _check_schema(t: pa.Table, want: pa.Schema, path) -> None:
    if not t.schema.equals(want, check_metadata=False):
        raise LabelError(f"{path}: schema {t.schema} is not the stored form {want}")


def write_carried(files, path) -> None:
    t = pa.Table.from_pylist([_file_record(f) for f in files], schema=CARRIED_SCHEMA)
    pq.write_table(t, str(path), compression="zstd")


def read_carried(path) -> tuple:
    t = pq.read_table(str(path))
    _check_schema(t, CARRIED_SCHEMA, path)
    return tuple(_file_from(r) for r in t.to_pylist())


def write_counts(counts, path) -> None:
    t = pa.Table.from_pylist([dataclasses.asdict(c) for c in counts], schema=COUNTS_SCHEMA)
    pq.write_table(t, str(path), compression="zstd")


def read_counts(path) -> tuple:
    t = pq.read_table(str(path))
    _check_schema(t, COUNTS_SCHEMA, path)
    return tuple(QuestionCounts(**r) for r in t.to_pylist())
