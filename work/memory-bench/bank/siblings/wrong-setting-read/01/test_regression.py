from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, reminders
from clinic_lite.errors import ValidationError
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_48_hour_late_cancel_window_is_followed(conn, doctor, patient, monkeypatch):
    monkeypatch.setenv("CLINIC_LATE_CANCEL_HOURS", "48")
    visit = appointments.book(conn, patient["id"], doctor["id"], SLOT + timedelta(days=1), now=NOW)
    assert appointments.cancel(conn, visit["id"], reason="travelling", now=SLOT - timedelta(hours=6))["late_cancel"] is True

