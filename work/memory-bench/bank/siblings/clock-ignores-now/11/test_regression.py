from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_date_of_birth_after_today_is_refused(conn):
    with pytest.raises(ValidationError):
        patients.register(conn, "Baby Khan", date_of_birth=date(2026, 3, 20), now=NOW)
    born = patients.register(conn, "Baby Khan", date_of_birth=date(2026, 3, 1), now=NOW)
    assert born["date_of_birth"] == date(2026, 3, 1)

