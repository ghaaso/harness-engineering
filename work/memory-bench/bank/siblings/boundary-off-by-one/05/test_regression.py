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

def test_the_last_slot_ends_when_the_doctor_stops(conn):
    doc = scheduling.create_doctor(conn, "Dr Omar Farooq", tz="Asia/Karachi", fee_paise=150_000, slot_minutes=20)
    scheduling.set_working_hours(conn, doc["id"], 1, [(time(9), time(10))])  # Tuesday
    scheduling.set_working_hours(conn, doc["id"], 2, [(time(9), time(10, 10))])  # Wednesday

    def offered(day):
        return [f"{at.astimezone(KARACHI):%H:%M}" for at in scheduling.available_slots(conn, doc["id"], day, now=NOW)]

    assert offered(date(2026, 3, 3)) == ["09:00", "09:20", "09:40"]
    assert offered(date(2026, 3, 4)) == ["09:00", "09:20", "09:40"]

