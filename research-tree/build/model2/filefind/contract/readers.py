"""Typed readers of the contract's tables: one reader for the JSON fixture and for the corpus's Parquet files.

Spec M15 point 2: the stand-in's records are JSON under exactly the contract's column names, "so one typed reader
serves the fixture and the corpus". Both sources go through `read_rows`, which checks every column of every row with
the kinds in `schema.py`. When Player 1's fixture arrives only `read_json_fixture` (the JSON adapter) may need a change.
"""
from __future__ import annotations

import dataclasses
import json
from pathlib import Path as FsPath
from typing import Any, Iterable

import pyarrow as pa
import pyarrow.parquet as pq

from .schema import META, ROW_CLASSES, ROW_RULES, TABLES, ContractError, arrow_schema


@dataclasses.dataclass(frozen=True)
class Meta:
    train_until: Any
    gap_days: float
    test_from: Any
    other: tuple  # (key, JSON value) pairs, sorted: keys the contract does not name, kept as given


@dataclasses.dataclass(frozen=True)
class Fixture:
    meta: Meta
    tables: dict  # table name -> tuple of rows


def read_row(table: str, record: dict, src: str, where: str | None = None):
    if table not in TABLES:
        raise ContractError(f"no table {table!r} in the contract")
    if src not in ("json", "arrow"):
        raise ValueError(f"src must be 'json' or 'arrow', not {src!r}")
    where = where or table
    if not isinstance(record, dict):
        raise ContractError(f"{where}: a row must be an object, got {type(record).__name__}")
    cols = TABLES[table]
    names = [c for c, _ in cols]
    missing = [c for c in names if c not in record]
    extra = sorted(set(record) - set(names))
    if missing or extra:
        raise ContractError(f"{where}: columns missing {missing}, not in the contract {extra}")
    row = ROW_CLASSES[table](**{c: k.check(record[c], src, f"{where}.{c}") for c, k in cols})
    rule = ROW_RULES.get(table)
    if rule is not None:
        rule(row)
    return row


def read_rows(table: str, records: Iterable[dict], src: str) -> tuple:
    return tuple(read_row(table, r, src, f"{table}[{i}]") for i, r in enumerate(records))


def row_to_json(table: str, row) -> dict:
    return {c: k.to_json(getattr(row, c)) for c, k in TABLES[table]}


def read_meta(obj: dict) -> Meta:
    if not isinstance(obj, dict):
        raise ContractError("meta: not an object")
    missing = [k for k, _ in META if k not in obj]
    if missing:
        raise ContractError(f"meta: keys missing {missing}")
    vals = {k: kind.check(obj[k], "json", f"meta.{k}") for k, kind in META}
    if not vals["train_until"] < vals["test_from"]:
        raise ContractError("meta: train_until must come before test_from")
    named = {k for k, _ in META}
    other = tuple(sorted((k, json.dumps(v, sort_keys=True)) for k, v in obj.items() if k not in named))
    return Meta(other=other, **vals)


def meta_to_json(meta: Meta) -> dict:
    out = {k: kind.to_json(getattr(meta, k)) for k, kind in META}
    out.update({k: json.loads(v) for k, v in meta.other})
    return out


# --- JSON (the fixture) ----------------------------------------------------------------------------------------------

def read_json_fixture(path) -> Fixture:
    """Read a fixture file: {"meta": {...}, "tables": {"<table>": [rows...], ...}}. Every contract table must be
    present (an empty list is allowed); a table the contract does not have raises."""
    obj = json.loads(FsPath(path).read_text(encoding="utf-8"))
    if not isinstance(obj, dict) or set(obj) != {"meta", "tables"}:
        raise ContractError("fixture: the top level must hold exactly 'meta' and 'tables'")
    tables = obj["tables"]
    if not isinstance(tables, dict):
        raise ContractError("fixture: 'tables' is not an object")
    missing = sorted(set(TABLES) - set(tables))
    extra = sorted(set(tables) - set(TABLES))
    if missing or extra:
        raise ContractError(f"fixture: tables missing {missing}, not in the contract {extra}")
    return Fixture(meta=read_meta(obj["meta"]),
                   tables={t: read_rows(t, tables[t], "json") for t in TABLES})


def fixture_to_json(fx: Fixture) -> str:
    """The canonical text of a fixture file: keys sorted, one space indent, UTF-8, a final newline."""
    obj = {"meta": meta_to_json(fx.meta),
           "tables": {t: [row_to_json(t, r) for r in fx.tables[t]] for t in TABLES}}
    return json.dumps(obj, sort_keys=True, indent=1, ensure_ascii=False) + "\n"


# --- Parquet (the corpus) --------------------------------------------------------------------------------------------

def write_parquet(table: str, rows: Iterable, path) -> None:
    records = [row_to_arrow(table, r) for r in rows]
    t = pa.Table.from_pylist(records, schema=arrow_schema(table))
    pq.write_table(t, str(path), compression="zstd")


def row_to_arrow(table: str, row) -> dict:
    def conv(v):
        if dataclasses.is_dataclass(v):
            return {f.name: conv(getattr(v, f.name)) for f in dataclasses.fields(v)}
        if isinstance(v, tuple):
            return [conv(x) for x in v]
        return v
    return {c: conv(getattr(row, c)) for c, _ in TABLES[table]}


def read_parquet(table: str, path) -> tuple:
    """Read one contract table from Parquet. The file's columns must be exactly the contract's, each with the Arrow
    type the contract's format implies (times as timestamp[us, UTC])."""
    if table not in TABLES:
        raise ContractError(f"no table {table!r} in the contract")
    t = pq.read_table(str(path))
    want = arrow_schema(table)
    got_names, want_names = list(t.schema.names), list(want.names)
    if sorted(got_names) != sorted(want_names):
        raise ContractError(f"{table} ({path}): columns {got_names}, the contract has {want_names}")
    for f in want:
        g = t.schema.field(f.name).type
        if not g.equals(f.type):
            raise ContractError(f"{table}.{f.name} ({path}): Arrow type {g}, the contract's format is {f.type}")
    return read_rows(table, t.to_pylist(), "arrow")
