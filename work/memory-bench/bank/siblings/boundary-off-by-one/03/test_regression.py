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

def test_a_no_show_can_be_marked_once_the_grace_is_over(conn, doctor, patient):
    first, second = booked(conn, doctor, patient), booked(conn, doctor, patient, SLOT + timedelta(minutes=15))
    with pytest.raises(ValidationError):
        appointments.mark_no_show(conn, first["id"], now=first["starts_at"] + timedelta(minutes=15) - SECOND)
    assert appointments.mark_no_show(conn, second["id"], now=second["starts_at"] + timedelta(minutes=15))["status"] == "no_show"

