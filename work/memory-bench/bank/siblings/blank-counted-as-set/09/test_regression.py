from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, staff
from clinic_lite.config import env_bool
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_imported_patients_with_no_phone_are_registered(conn):
    text = "name,phone,email\nRabia Anwar,,rabia@example.com\nKamran Shah,0302-4445556,\n"
    report = imports.import_patients(conn, text, filename="old-system.csv", now=NOW)
    assert (report["created"], report["errors"]) == (2, [])

