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

def test_a_london_reminder_goes_out_24_hours_ahead(monkeypatch):
    monkeypatch.setenv("CLINIC_TZ", "Europe/London")
    starts = utc(2026, 3, 29, 11, 0)  # Sunday 12:00 BST
    assert reminders.send_time(starts, utc(2026, 3, 25, 9, 0)) == utc(2026, 3, 28, 11, 0)  # Saturday 11:00 GMT

