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

def test_a_slot_on_the_october_night_lasts_its_15_minutes(conn, patient, other_patient):
    london = london_doctor(conn, 6, time(0), time(4))
    october = utc(2026, 10, 20, 9, 0)
    first = appointments.book(conn, patient["id"], london["id"], utc(2026, 10, 25, 0, 45), now=october)  # 01:45 BST
    assert first["ends_at"] - first["starts_at"] == timedelta(minutes=15)
    second = appointments.book(conn, other_patient["id"], london["id"], utc(2026, 10, 25, 1, 0), now=october)  # 01:00 GMT
    assert second["starts_at"] == utc(2026, 10, 25, 1, 0)

