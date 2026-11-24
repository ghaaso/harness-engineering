from datetime import datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, reminders
from clinic_lite.errors import ValidationError
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi

def test_a_48_hour_reminder_lead_is_followed(monkeypatch):
    monkeypatch.setenv("CLINIC_REMINDER_HOURS", "48")
    starts = SLOT + timedelta(days=3)
    assert reminders.send_time(starts, NOW) == starts - timedelta(hours=48)

