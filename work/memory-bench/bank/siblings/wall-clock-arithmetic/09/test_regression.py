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

def test_a_no_show_on_the_october_night_needs_only_its_grace_period(conn, patient):
    london = london_doctor(conn, 6, time(0), time(4))
    october = utc(2026, 10, 20, 9, 0)
    visit = appointments.book(conn, patient["id"], london["id"], utc(2026, 10, 25, 0, 45), now=october)  # 01:45 BST
    assert appointments.mark_no_show(conn, visit["id"], now=utc(2026, 10, 25, 1, 1))["status"] == "no_show"

