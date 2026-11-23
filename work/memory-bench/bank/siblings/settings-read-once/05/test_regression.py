from datetime import date, datetime, timedelta, timezone

import pytest
from psycopg.conninfo import conninfo_to_dict, make_conninfo

from clinic_lite import appointments, billing, db, patients, reminders, scheduling, staff
from clinic_lite.errors import Unauthorized, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_the_clinic_day_follows_the_clinic_time_zone(monkeypatch):
    evening = datetime(2026, 3, 2, 20, 0, tzinfo=UTC)
    monkeypatch.setenv("CLINIC_TZ", "Asia/Tokyo")
    assert patients.clinic_today(evening) == date(2026, 3, 3)
    monkeypatch.setenv("CLINIC_TZ", "America/New_York")
    assert patients.clinic_today(evening) == date(2026, 3, 2)

