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

def test_a_london_doctors_day_ends_at_their_midnight(conn, patient):
    london = london_doctor(conn, 0, time(0), time(1))  # Mondays 00:00-01:00
    visit = appointments.book(conn, patient["id"], london["id"], utc(2026, 3, 29, 23, 15), now=NOW)  # Monday 00:15 BST
    assert appointments.day_schedule(conn, london["id"], date(2026, 3, 29)) == []
    assert [a["id"] for a in appointments.day_schedule(conn, london["id"], date(2026, 3, 30))] == [visit["id"]]

