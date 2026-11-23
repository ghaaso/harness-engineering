from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, reminders, scheduling, staff
from clinic_lite.errors import Conflict, Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_free_slots_today_start_half_an_hour_from_now(conn, doctor):
    now = datetime(2026, 3, 2, 4, 10, tzinfo=UTC)  # Monday 09:10 in Karachi
    free = scheduling.available_slots(conn, doctor["id"], date(2026, 3, 2), now=now)
    assert (len(free), free[:1]) == (13, [datetime(2026, 3, 2, 4, 45, tzinfo=UTC)])

