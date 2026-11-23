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

def test_check_in_opens_an_hour_ahead_on_the_march_night(conn, patient):
    london = london_doctor(conn, 6, time(0), time(4))
    visit = appointments.book(conn, patient["id"], london["id"], utc(2026, 3, 29, 1, 30), now=NOW)  # 02:30 BST
    assert appointments.check_in(conn, visit["id"], now=utc(2026, 3, 29, 1, 0))["status"] == "checked_in"

