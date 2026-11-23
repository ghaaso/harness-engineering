from datetime import date

import pytest

from clinic_lite import billing, imports, money, patients, staff
from clinic_lite.config import get_settings
from clinic_lite.errors import ConfigError, ValidationError
from conftest import NOW

def test_a_price_list_with_one_bad_code_writes_nothing(conn):
    text = "code,name,price\nCBC,Blood count,Rs 1200\nXRAY CHEST,Chest X-ray,Rs 1500\n"
    report = imports.import_services(conn, text, filename="prices.csv")
    assert [error["line"] for error in report["errors"]] == [3]
    assert conn.execute("SELECT count(*) AS n FROM services").fetchone()["n"] == 0

