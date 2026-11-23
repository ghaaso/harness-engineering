from datetime import date, datetime, time, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked
from conftest import NOW

UTC = timezone.utc


def utc(*args):
    return datetime(*args, tzinfo=UTC)


def london_doctor(conn, weekday, start, end):
    row = scheduling.create_doctor(conn, "Dr Emma Hale", tz="Europe/London", fee_paise=500_000)
    scheduling.set_working_hours(conn, row["id"], weekday, [(start, end)])
    return row

def test_cancelling_23_and_a_half_hours_ahead_is_late(conn, patient):
    london = london_doctor(conn, 6, time(9), time(13))  # Sundays
    visit = appointments.book(conn, patient["id"], london["id"], utc(2026, 3, 29, 9, 0), now=NOW)  # 10:00 BST
    done = appointments.cancel(conn, visit["id"], reason="travelling", now=utc(2026, 3, 28, 9, 30))  # 09:30 GMT
    assert done["late_cancel"] is True

