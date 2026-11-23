from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_no_show_waits_for_the_start_and_can_be_marked_next_day(conn, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    with pytest.raises(ValidationError):
        appointments.mark_no_show(conn, visit["id"], now=SLOT - timedelta(minutes=5))
    assert appointments.mark_no_show(conn, visit["id"], now=SLOT + timedelta(days=1, minutes=5))["status"] == "no_show"

