from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_slot_a_day_ahead_can_be_booked(conn, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    assert (visit["starts_at"], visit["booked_at"]) == (SLOT, NOW)

