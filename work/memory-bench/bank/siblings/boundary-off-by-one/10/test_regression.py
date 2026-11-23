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

def test_a_locked_pin_works_again_when_the_lock_runs_out(conn, monkeypatch):
    monkeypatch.setenv("CLINIC_PIN_MAX_ATTEMPTS", "1")
    desk = staff.create(conn, "Bilal Ahmed", role="desk", pin="7391")
    with pytest.raises(Locked):
        staff.verify(conn, desk["id"], "5555", now=NOW)
    until = NOW + timedelta(minutes=15)
    with pytest.raises(Locked):
        staff.verify(conn, desk["id"], "7391", now=until - SECOND)
    assert staff.verify(conn, desk["id"], "7391", now=until)["failed_attempts"] == 0

