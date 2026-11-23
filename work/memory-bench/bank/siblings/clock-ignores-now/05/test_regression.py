from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_free_slots_start_half_an_hour_after_now(conn, doctor):
    now = datetime(2026, 3, 3, 4, 10, tzinfo=UTC)  # 09:10 in Karachi
    free = scheduling.available_slots(conn, doctor["id"], date(2026, 3, 3), now=now)
    assert (len(free), free[:1]) == (13, [datetime(2026, 3, 3, 4, 45, tzinfo=UTC)])

