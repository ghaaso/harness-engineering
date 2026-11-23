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

def test_no_reminder_goes_out_at_half_past_ten_at_night(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT + timedelta(days=1), now=NOW)
    reminders.plan(conn, now=NOW)
    sent = []
    late_evening = datetime(2026, 3, 3, 17, 30, tzinfo=UTC)  # Tuesday 22:30 in Karachi
    assert reminders.send_due(conn, lambda *message: sent.append(message), now=late_evening)["sent"] == 0
    assert sent == []

