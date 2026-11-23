from datetime import date, datetime, timedelta, timezone

import pytest
from psycopg.conninfo import conninfo_to_dict, make_conninfo

from clinic_lite import appointments, billing, db, patients, reminders, scheduling, staff
from clinic_lite.errors import Unauthorized, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_national_number_takes_the_configured_country_code(monkeypatch):
    monkeypatch.setenv("CLINIC_DEFAULT_COUNTRY_CODE", "44")
    assert patients.normalize_phone("07700 900123") == "+447700900123"
    monkeypatch.setenv("CLINIC_DEFAULT_COUNTRY_CODE", "971")
    assert patients.normalize_phone("050 123 4567") == "+971501234567"

