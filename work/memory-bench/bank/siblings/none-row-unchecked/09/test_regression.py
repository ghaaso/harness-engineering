from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, patients, scheduling, staff
from clinic_lite.errors import NotFound
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
MISSING = 404

def test_searching_an_unknown_record_number_finds_no_one(conn, patient):
    assert patients.search(conn, "MRN-999999") == []
    assert patients.search(conn, patient["mrn"]) == [patient]

