from datetime import date, datetime, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
KARACHI = ZoneInfo("Asia/Karachi")
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_reminder_due_in_quiet_hours_goes_out_just_before_they_start():
    starts = datetime(2026, 3, 5, 1, 30, tzinfo=UTC)  # Thursday 06:30 in Karachi
    assert reminders.send_time(starts, NOW) == datetime(2026, 3, 3, 15, 59, tzinfo=UTC)  # Tuesday 20:59

