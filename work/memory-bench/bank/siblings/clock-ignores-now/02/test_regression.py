from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_check_in_half_an_hour_early_is_recorded_at_that_time(conn, doctor, patient):
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    at = SLOT - timedelta(minutes=30)
    assert appointments.check_in(conn, visit["id"], now=at)["checked_in_at"] == at

