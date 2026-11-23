from datetime import date, datetime, timedelta, timezone

import pytest
from psycopg.conninfo import conninfo_to_dict, make_conninfo

from clinic_lite import appointments, billing, db, patients, reminders, scheduling, staff
from clinic_lite.errors import Unauthorized, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_the_reminder_lead_time_follows_the_setting(monkeypatch):
    starts = datetime(2026, 3, 6, 6, 0, tzinfo=UTC)  # Friday 11:00 in Karachi
    for hours in (48, 72):
        monkeypatch.setenv("CLINIC_REMINDER_HOURS", str(hours))
        assert reminders.send_time(starts, NOW) == starts - timedelta(hours=hours)

