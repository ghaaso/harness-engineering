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

def test_a_booking_an_hour_ahead_still_gets_its_reminder():
    starts = datetime(2026, 3, 3, 8, 0, tzinfo=UTC)  # Tuesday 13:00 in Karachi
    assert reminders.send_time(starts, starts - timedelta(hours=1)) == starts - timedelta(hours=1)
    assert reminders.send_time(starts, starts - timedelta(hours=1) + SECOND) is None

