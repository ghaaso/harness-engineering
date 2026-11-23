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

def test_check_in_opens_exactly_an_hour_before(conn, doctor, patient):
    early, on_time = booked(conn, doctor, patient), booked(conn, doctor, patient, SLOT + timedelta(minutes=15))
    with pytest.raises(ValidationError):
        appointments.check_in(conn, early["id"], now=early["starts_at"] - timedelta(hours=1) - SECOND)
    assert appointments.check_in(conn, on_time["id"], now=on_time["starts_at"] - timedelta(hours=1))["status"] == "checked_in"

