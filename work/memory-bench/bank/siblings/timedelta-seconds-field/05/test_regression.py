from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_slot_a_day_and_ten_minutes_ahead_can_be_booked(conn, doctor, patient):
    now = SLOT - timedelta(days=1, minutes=10)
    assert appointments.book(conn, patient["id"], doctor["id"], SLOT, now=now)["starts_at"] == SLOT

