from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, scheduling
from clinic_lite.errors import Conflict
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
TUESDAY = date(2026, 3, 3)

def test_an_imported_date_of_birth_is_kept(conn):
    imports.import_patients(conn, "name,phone,date_of_birth\nZainab Bibi,0300-1112233,01/06/1950\n", filename="old.csv", now=NOW)
    [zainab] = patients.search(conn, "Zainab")
    assert zainab["date_of_birth"] == date(1950, 6, 1)

