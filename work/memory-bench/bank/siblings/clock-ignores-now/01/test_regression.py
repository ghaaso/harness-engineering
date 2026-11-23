from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_only_a_cancellation_inside_24_hours_is_late(conn, doctor, patient, other_patient):
    early = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    close = appointments.book(conn, other_patient["id"], doctor["id"], SLOT + timedelta(minutes=15), now=NOW)
    assert appointments.cancel(conn, early["id"], reason="travelling", now=NOW)["late_cancel"] is False
    assert appointments.cancel(conn, close["id"], reason="unwell", now=SLOT - timedelta(hours=2))["late_cancel"] is True

