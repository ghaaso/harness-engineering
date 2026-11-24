from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, imports, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, Unauthorized, ValidationError
from conftest import MANAGER_PIN, NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi
MONDAY = date(2026, 3, 2)

def test_a_reminder_goes_out_as_many_hours_ahead_as_set(monkeypatch):
    monkeypatch.setenv("CLINIC_REMINDER_HOURS", "3")
    afternoon = SLOT + timedelta(hours=6)  # Tuesday 15:00 in Karachi
    assert reminders.send_time(afternoon, NOW) == afternoon - timedelta(hours=3)

