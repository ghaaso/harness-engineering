"""The data contract's side of the model build (unit mb-FIX): typed readers of the contract's tables and the stand-in
fixture. Contract: docs/program/hypotheses/one-model/DATA-CONTRACT.md v0.3; specification M15."""
from .readers import Fixture, Meta, read_json_fixture, read_parquet, read_row, read_rows, write_parquet
from .schema import TABLES, ContractError

__all__ = ["Fixture", "Meta", "read_json_fixture", "read_parquet", "read_row", "read_rows", "write_parquet",
           "TABLES", "ContractError"]
