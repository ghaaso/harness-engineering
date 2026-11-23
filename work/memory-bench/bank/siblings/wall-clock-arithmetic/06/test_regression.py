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

def test_a_pin_locked_on_the_october_night_opens_after_its_quarter_hour(conn, monkeypatch):
    monkeypatch.setenv("CLINIC_TZ", "Europe/London")
    monkeypatch.setenv("CLINIC_PIN_MAX_ATTEMPTS", "1")
    desk = staff.create(conn, "Bilal Ahmed", role="desk", pin="7391")
    at = utc(2026, 10, 25, 0, 50)  # 01:50 BST
    with pytest.raises(Locked):
        staff.verify(conn, desk["id"], "5555", now=at)
    assert staff.verify(conn, desk["id"], "7391", now=at + timedelta(minutes=16))["failed_attempts"] == 0

