from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, imports, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, Unauthorized, ValidationError
from conftest import MANAGER_PIN, NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi
MONDAY = date(2026, 3, 2)

def test_a_cancel_two_hours_ahead_is_late_and_27_hours_ahead_is_not(conn, doctor, patient, other_patient):
    soon = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    later = appointments.book(conn, other_patient["id"], doctor["id"], SLOT + timedelta(days=1), now=NOW)
    assert appointments.cancel(conn, soon["id"], reason="unwell", now=SLOT - timedelta(hours=2))["late_cancel"] is True
    assert appointments.cancel(conn, later["id"], reason="travelling", now=SLOT - timedelta(hours=3))["late_cancel"] is False

