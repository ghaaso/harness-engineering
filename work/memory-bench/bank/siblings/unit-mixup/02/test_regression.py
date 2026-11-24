from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, imports, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, Unauthorized, ValidationError
from conftest import MANAGER_PIN, NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi
MONDAY = date(2026, 3, 2)

def test_the_first_free_slot_leaves_time_to_get_there(conn, doctor):
    twenty_to_nine = NOW + timedelta(minutes=40)  # 08:40 on Monday in Karachi
    slots = scheduling.available_slots(conn, doctor["id"], MONDAY, now=twenty_to_nine)
    assert slots[:2] == [datetime(2026, 3, 2, 4, 15, tzinfo=UTC), datetime(2026, 3, 2, 4, 30, tzinfo=UTC)]

