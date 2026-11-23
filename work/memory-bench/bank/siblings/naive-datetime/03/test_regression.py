from datetime import date, datetime, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
KARACHI = ZoneInfo("Asia/Karachi")
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_booking_stamped_with_no_time_zone_is_refused(conn, doctor, patient):
    with pytest.raises(ValidationError):
        appointments.book(conn, patient["id"], doctor["id"], SLOT, now=datetime(2026, 3, 2, 8, 0))
    assert appointments.upcoming_for_patient(conn, patient["id"], now=NOW) == []

