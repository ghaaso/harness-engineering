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

def test_a_cancellation_a_full_day_ahead_is_not_late(conn, doctor, patient):
    ahead, short = booked(conn, doctor, patient), booked(conn, doctor, patient, SLOT + timedelta(minutes=15))
    early = appointments.cancel(conn, ahead["id"], reason="travelling", now=ahead["starts_at"] - timedelta(hours=24))
    assert early["late_cancel"] is False
    late = appointments.cancel(conn, short["id"], reason="travelling", now=short["starts_at"] - timedelta(hours=24) + SECOND)
    assert late["late_cancel"] is True

