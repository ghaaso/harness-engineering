from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_an_appointment_moves_until_it_starts(conn, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    assert appointments.reschedule(conn, visit["id"], SLOT + timedelta(hours=1), now=NOW)["starts_at"] == SLOT + timedelta(hours=1)
    with pytest.raises(Conflict):
        appointments.reschedule(conn, visit["id"], SLOT + timedelta(hours=2), now=SLOT + timedelta(days=1, hours=1))

