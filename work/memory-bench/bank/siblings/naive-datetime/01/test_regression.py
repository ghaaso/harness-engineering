from datetime import date, datetime, timedelta, timezone
from zoneinfo import ZoneInfo

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
KARACHI = ZoneInfo("Asia/Karachi")
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_doctors_free_slots_are_listed(conn, doctor):
    free = scheduling.available_slots(conn, doctor["id"], date(2026, 3, 3), now=NOW)
    assert (len(free), free[0]) == (16, SLOT)

