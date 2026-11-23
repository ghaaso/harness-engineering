from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_cancel_27_hours_ahead_is_on_time_and_2_hours_ahead_is_late(conn, doctor, patient, other_patient):
    early = appointments.book(conn, patient["id"], doctor["id"], SLOT + timedelta(days=1), now=NOW)
    close = appointments.book(conn, other_patient["id"], doctor["id"], SLOT, now=NOW)
    assert appointments.cancel(conn, early["id"], reason="travelling", now=SLOT - timedelta(hours=3))["late_cancel"] is False
    assert appointments.cancel(conn, close["id"], reason="unwell", now=SLOT - timedelta(hours=2))["late_cancel"] is True

