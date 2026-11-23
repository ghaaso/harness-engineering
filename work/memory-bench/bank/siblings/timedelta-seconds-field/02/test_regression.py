from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_patient_can_check_in_late_but_not_a_day_early(conn, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    with pytest.raises(ValidationError):
        appointments.check_in(conn, visit["id"], now=SLOT - timedelta(days=1, minutes=30))
    assert appointments.check_in(conn, visit["id"], now=SLOT + timedelta(minutes=10))["status"] == "checked_in"

