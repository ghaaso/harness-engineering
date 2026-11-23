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

def test_the_slots_either_side_of_a_booking_stay_free(conn, doctor, patient):
    booked(conn, doctor, patient, SLOT + timedelta(minutes=15))
    free = scheduling.available_slots(conn, doctor["id"], date(2026, 3, 3), now=NOW)
    assert SLOT + timedelta(minutes=15) not in free
    assert SLOT in free, "09:00 is not offered"
    assert SLOT + timedelta(minutes=30) in free, "09:30 is not offered"

