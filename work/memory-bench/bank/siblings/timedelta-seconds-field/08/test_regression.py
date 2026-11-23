from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_reminder_goes_out_a_day_before():
    starts = datetime(2026, 3, 4, 6, 0, tzinfo=UTC)  # Wednesday 11:00 in Karachi
    assert reminders.send_time(starts, NOW) == starts - timedelta(hours=24)

