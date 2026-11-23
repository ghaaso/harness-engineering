from datetime import date, datetime, time, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, billing, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
KARACHI = ZoneInfo("Asia/Karachi")
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi
SECOND = timedelta(seconds=1)


def booked(conn, doctor, patient, at=SLOT):
    return appointments.book(conn, patient["id"], doctor["id"], at, now=NOW)

def test_check_in_closes_when_the_slot_ends(conn, doctor, patient):
    late, just_in_time = booked(conn, doctor, patient), booked(conn, doctor, patient, SLOT + timedelta(minutes=15))
    with pytest.raises(ValidationError):
        appointments.check_in(conn, late["id"], now=late["ends_at"])
    assert appointments.check_in(conn, just_in_time["id"], now=just_in_time["ends_at"] - SECOND)["status"] == "checked_in"

