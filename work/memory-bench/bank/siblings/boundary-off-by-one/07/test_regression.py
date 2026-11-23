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

def test_visits_just_outside_time_off_do_not_clash(conn, doctor, patient, other_patient):
    booked(conn, doctor, patient, SLOT)
    inside = booked(conn, doctor, other_patient, SLOT + timedelta(minutes=30))
    booked(conn, doctor, patient, SLOT + timedelta(hours=1))
    off = scheduling.add_time_off(conn, doctor["id"], SLOT + timedelta(minutes=15), SLOT + timedelta(hours=1), "school run")
    assert [a["id"] for a in scheduling.clashes_with_time_off(conn, off["id"])] == [inside["id"]]

