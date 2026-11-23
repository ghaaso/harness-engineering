import time as host
from datetime import date, datetime, time, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


@pytest.fixture(autouse=True)
def host_clock_in_utc(monkeypatch):
    monkeypatch.setenv("TZ", "UTC")  # as on the servers
    host.tzset()
    yield
    monkeypatch.undo()
    host.tzset()


def doctor_in(conn, tz, start, end, name="Dr Kenji Sato"):
    doc = scheduling.create_doctor(conn, name, tz=tz, fee_paise=200_000)
    for weekday in range(5):
        scheduling.set_working_hours(conn, doc["id"], weekday, [(start, end)])
    return doc


def local(day, hour, minute, tz):
    return datetime.combine(day, time(hour, minute), tzinfo=ZoneInfo(tz)).astimezone(UTC)

def test_a_new_york_evening_clinic_lists_its_tuesday_patients(conn, patient):
    ny = doctor_in(conn, "America/New_York", time(18), time(22), name="Dr Maria Lopez")
    visit = appointments.book(conn, patient["id"], ny["id"], local(date(2026, 3, 3), 20, 0, "America/New_York"), now=NOW)
    assert [a["id"] for a in appointments.day_schedule(conn, ny["id"], date(2026, 3, 3))] == [visit["id"]]

