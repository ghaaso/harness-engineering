from datetime import date, datetime, timezone

import pytest

from clinic_lite import imports, patients, scheduling

UTC = timezone.utc
JUST_AFTER_MIDNIGHT = datetime(2026, 3, 2, 20, 0, tzinfo=UTC)  # 01:00 on Tuesday 3 March in Karachi

def test_an_import_takes_a_birth_date_of_today(conn):
    text = "name,date_of_birth\nBaby of Hina Malik,2026-03-03\n"
    report = imports.import_patients(conn, text, filename="births.csv", now=JUST_AFTER_MIDNIGHT)
    assert (report["created"], report["errors"]) == (1, [])

