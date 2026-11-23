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

def test_quiet_hours_run_from_nine_at_night_to_eight_in_the_morning():
    def quiet(hour, minute, second=0):
        return reminders.in_quiet_hours(datetime(2026, 3, 2, hour, minute, second, tzinfo=KARACHI), KARACHI, 21, 8)

    assert [quiet(20, 59, 59), quiet(21, 0), quiet(7, 59, 59), quiet(8, 0)] == [False, True, True, False]

